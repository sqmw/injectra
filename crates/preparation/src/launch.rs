//! Launches owned derived apps from strategy-declared `LaunchSpec` (or verifies explicitly attached PIDs).
//! Never terminates an existing application.
use crate::{
    ArtifactKind, DataMode, LaunchSpec, PreparedArtifact, invalid, workspace::private_dir,
};
use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_common::paths_equal;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// Legacy v1 fallback for artifacts created before `LaunchSpec` was persisted.
fn fallback_launch_spec(a: &PreparedArtifact) -> LaunchSpec {
    let isolated_args = if cfg!(target_os = "macos") {
        vec![
            "--user-data-dir={profile}".into(),
            "--use-mock-keychain".into(),
        ]
    } else if cfg!(target_os = "windows") {
        vec![
            "--user-data-dir={profile}".into(),
            "--no-first-run".into(),
            "--no-default-browser-check".into(),
        ]
    } else {
        vec!["--user-data-dir={profile}".into()]
    };
    LaunchSpec {
        executable: a.executable.clone(),
        isolated_args,
        extra_args: Vec::new(),
        env: BTreeMap::new(),
    }
}

fn command(a: &PreparedArtifact, preflight: bool) -> Result<Command> {
    let fallback;
    let spec = match a.launch.as_ref() {
        Some(spec) => spec,
        None => {
            fallback = fallback_launch_spec(a);
            &fallback
        }
    };
    let mut c = Command::new(&spec.executable);
    if let Some(dir) = spec.executable.parent() {
        c.current_dir(dir);
    }
    for key in [
        "ELECTRON_RUN_AS_NODE",
        "NODE_OPTIONS",
        "DYLD_INSERT_LIBRARIES",
        "INJECTRA_PREFLIGHT_NONCE",
        "INJECTRA_PREFLIGHT_FILE",
    ] {
        c.env_remove(key);
    }
    for (k, v) in &spec.env {
        c.env(k, v);
    }
    for arg in &spec.extra_args {
        c.arg(arg);
    }
    if preflight || a.data_mode == DataMode::Isolated {
        let home = a
            .root()
            .join(if preflight { "preflight-home" } else { "home" });
        let profile = home.join("profile");
        private_dir(&profile)?;
        if cfg!(target_os = "macos") {
            private_dir(&home.join("Library/Application Support"))?;
            c.env("HOME", &home)
                .env("CFFIXED_USER_HOME", &home)
                .env("XDG_CONFIG_HOME", home.join(".config"))
                .env("XDG_CACHE_HOME", home.join(".cache"));
        } else if cfg!(target_os = "windows") {
            let roaming = home.join("AppData/Roaming");
            let local = home.join("AppData/Local");
            private_dir(&roaming)?;
            private_dir(&local)?;
            c.env("USERPROFILE", &home)
                .env("APPDATA", &roaming)
                .env("LOCALAPPDATA", &local);
        }
        let profile_text = profile.to_string_lossy();
        for arg in &spec.isolated_args {
            c.arg(arg.replace("{profile}", &profile_text));
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    c.stdin(Stdio::null());
    Ok(c)
}

fn confirmed_preflight(artifact_id: &str, nonce: &str, out_file: &Path, json_file: &Path) -> bool {
    if let Ok(text) = fs::read_to_string(json_file)
        && let Ok(v) = serde_json::from_str::<Value>(text.trim())
        && v["artifact"] == artifact_id
        && v["nonce"] == nonce
    {
        return true;
    }
    if let Ok(text) = fs::read_to_string(out_file) {
        return text
            .lines()
            .filter_map(|s| s.strip_prefix("INJECTRA_PREFLIGHT:"))
            .filter_map(|s| serde_json::from_str::<Value>(s).ok())
            .any(|v| v["artifact"] == artifact_id && v["nonce"] == nonce);
    }
    false
}

pub(crate) fn preflight(a: &PreparedArtifact) -> Result<()> {
    let nonce = uuid::Uuid::new_v4().to_string();
    let out = a.root().join("preflight.stdout");
    let err = a.root().join("preflight.stderr");
    let receipt = a.root().join("preflight.json");
    let mut child = command(a, true)?
        .env("INJECTRA_PREFLIGHT_NONCE", &nonce)
        .env("INJECTRA_PREFLIGHT_FILE", &receipt)
        .stdout(fs::File::create(&out)?)
        .stderr(fs::File::create(&err)?)
        .spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            if status.success() && confirmed_preflight(&a.id, &nonce, &out, &receipt) {
                return Ok(());
            }
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                format!("Bootstrap preflight failed: {}", err.display()),
            ));
        }
        if start.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(invalid("Owned bootstrap preflight timed out"));
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn find_running_exact(executable: &Path, expected_pid: Option<u32>) -> Result<Option<u32>> {
    #[cfg(target_os = "macos")]
    let processes = injectra_platform_macos::list_running_processes()?;
    #[cfg(target_os = "windows")]
    let processes = injectra_platform_windows::list_running_processes()?;
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let processes: Vec<injectra_platform_common::RunningProcess> = Vec::new();

    Ok(processes
        .into_iter()
        .find(|p| {
            paths_equal(&p.executable, executable) && expected_pid.is_none_or(|want| want == p.pid)
        })
        .map(|p| p.pid))
}

pub fn launch(a: &PreparedArtifact) -> Result<u32> {
    a.verify()?;
    if a.kind() == ArtifactKind::AttachedRuntime {
        let pid = a
            .attached_pid
            .ok_or_else(|| invalid("Missing attached PID on V8 artifact"))?;
        if find_running_exact(&a.executable, Some(pid))?.is_some() {
            return Ok(pid);
        }
        return Err(Error::prepare(
            ErrorKind::TargetNotFound,
            format!("Attached target PID {pid} is no longer running with its verified executable"),
        ));
    }
    // Existing exact derived-path instance reconnects; originals are never selected.
    if let Some(pid) = find_running_exact(&a.executable, None)? {
        return Ok(pid);
    }
    let log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(a.root().join("process.log"))?;
    let mut child = command(a, false)?
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()?;
    let pid = child.id();
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(pid)
}
