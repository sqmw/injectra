use super::{
    discover_running_endpoints_for_executable,
    probe::{
        is_cdp_endpoint_ready, is_tcp_loopback_open, parse_bidi_log_port,
        read_devtools_active_port, resolve_requested_port, session_log_path,
        unique_sandbox_profile_dir,
    },
};
use crate::{
    AcquiredSession, HostFamily, LaunchPlan,
    acquire::{AcquiredSessionDescriptor, DataDirPolicy},
    inspect::{JCEF_LAUNCH_UNSUPPORTED_MSG, is_jcef_host, launch_plan_for_host},
    inspect_app,
    ownership::{launch_failure, owns_temporary},
};
use injectra_core::{Error, ErrorKind, Result};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub struct LoopbackAcquireRequest<'a> {
    pub app: &'a Path,
    pub executable: &'a Path,
    pub host_family: HostFamily,
    pub engine: &'a str,
    pub route: &'a str,
    pub requested_port: Option<u16>,
    pub data_policy: &'a DataDirPolicy,
    pub extra_args: &'a [String],
    pub extra_env: &'a BTreeMap<String, String>,
    pub wait_ms: u64,
}

fn apply_qtwebengine_sandbox_env(cmd: &mut Command, dir: &Path) {
    #[cfg(target_os = "macos")]
    {
        cmd.env("HOME", dir);
        cmd.env("CFFIXED_USER_HOME", dir);
        cmd.env("XDG_CONFIG_HOME", dir.join(".config"));
        cmd.env("XDG_CACHE_HOME", dir.join(".cache"));
        cmd.env("XDG_DATA_HOME", dir.join(".local/share"));
    }
    #[cfg(target_os = "windows")]
    {
        // Note: Win32 apps calling SHGetKnownFolderPath directly may still require app-specific flags.
        cmd.env("USERPROFILE", dir);
        cmd.env("APPDATA", dir.join("AppData").join("Roaming"));
        cmd.env("LOCALAPPDATA", dir.join("AppData").join("Local"));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        cmd.env("HOME", dir);
        cmd.env("XDG_CONFIG_HOME", dir.join(".config"));
        cmd.env("XDG_CACHE_HOME", dir.join(".cache"));
        cmd.env("XDG_DATA_HOME", dir.join(".local/share"));
    }
}

fn ensure_qtwebengine_sandbox_dirs(dir: &Path) {
    #[cfg(target_os = "macos")]
    for sub in [
        "Library/Application Support",
        ".config",
        ".cache",
        ".local/share",
    ] {
        let _ = fs::create_dir_all(dir.join(sub));
    }
    #[cfg(target_os = "windows")]
    for sub in ["AppData/Roaming", "AppData/Local"] {
        let _ = fs::create_dir_all(dir.join(sub));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    for sub in [".config", ".cache", ".local/share"] {
        let _ = fs::create_dir_all(dir.join(sub));
    }
}

pub(crate) fn prepare_loopback_command(
    plan: &LaunchPlan,
    host_family: HostFamily,
    engine: &str,
    route: &str,
    user_data_abs: Option<&Path>,
    extra_args: &[String],
    extra_env: &BTreeMap<String, String>,
) -> (Command, Vec<String>) {
    let mut cmd = Command::new(&plan.executable);
    cmd.env_remove("ELECTRON_RUN_AS_NODE");
    let mut final_args = Vec::new();
    if route == "gecko-bidi" {
        if let Some(profile_dir) = user_data_abs {
            final_args.push("-profile".into());
            final_args.push(profile_dir.to_string_lossy().into_owned());
        }
        final_args.extend(plan.arguments.iter().cloned());
    } else {
        final_args.extend(plan.arguments.iter().cloned());
        if let Some(dir) = user_data_abs {
            if engine == "webview2" {
                cmd.env("WEBVIEW2_USER_DATA_FOLDER", dir);
            } else if host_family == HostFamily::QtWebEngine {
                apply_qtwebengine_sandbox_env(&mut cmd, dir);
            } else {
                final_args.push(format!("--user-data-dir={}", dir.display()));
            }
        }
    }
    for (k, v) in &plan.environment {
        cmd.env(k, v);
    }
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    final_args.extend(extra_args.iter().cloned());
    cmd.args(&final_args);
    (cmd, final_args)
}

fn spawn_and_wait_loopback(
    mut cmd: Command,
    executable: &Path,
    route: &str,
    port: u16,
    user_data_abs: Option<&Path>,
    wait_ms: u64,
    temporary: bool,
) -> Result<(std::process::Child, u16, PathBuf)> {
    let log_path = session_log_path(route)?;
    let stdout_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&log_path)?;
    let stderr_file = stdout_file.try_clone()?;
    cmd.stdin(Stdio::null())
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file));

    let mut child = cmd.spawn().map_err(|e| {
        Error::prepare(
            ErrorKind::Connection,
            format!("Failed to launch {}: {e}", executable.display()),
        )
    })?;
    let child_pid = child.id();

    let deadline = Instant::now() + Duration::from_millis(wait_ms.max(1000));
    let mut confirmed_port = port;
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|err| launch_failure(err.into(), &mut child, confirmed_port, temporary))?
        {
            let log_tail = fs::read_to_string(&log_path).unwrap_or_default();
            return Err(Error::prepare(
                ErrorKind::Connection,
                format!(
                    "Launched process exited early with {status} before {route} became ready (pid={child_pid}, log: {}): {}",
                    log_path.display(),
                    log_tail
                        .lines()
                        .rev()
                        .take(5)
                        .collect::<Vec<_>>()
                        .join(" | ")
                ),
            ));
        }
        if route == "cdp" {
            if is_cdp_endpoint_ready(confirmed_port) {
                break;
            }
            if let Some(dir) = user_data_abs
                && let Some(active) = read_devtools_active_port(dir)
                && is_cdp_endpoint_ready(active)
            {
                confirmed_port = active;
                break;
            }
        } else if let Some(logged_port) = parse_bidi_log_port(&log_path) {
            confirmed_port = logged_port;
            if is_tcp_loopback_open(confirmed_port) {
                break;
            }
        } else if is_tcp_loopback_open(confirmed_port) {
            break;
        }
        if Instant::now() >= deadline {
            let err = Error::prepare(
                ErrorKind::Timeout,
                format!(
                    "Timed out after {wait_ms}ms waiting for {route} on 127.0.0.1:{confirmed_port} (log: {})",
                    log_path.display()
                ),
            );
            return Err(launch_failure(err, &mut child, confirmed_port, temporary));
        }
        thread::sleep(Duration::from_millis(100));
    }
    Ok((child, confirmed_port, log_path))
}

pub fn acquire_managed_loopback(req: &LoopbackAcquireRequest<'_>) -> Result<AcquiredSession> {
    if req.route != "cdp" && req.route != "gecko-bidi" {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            format!("Unsupported loopback session launch route: {}", req.route),
        ));
    }
    if req.route == "gecko-bidi" && req.engine != "gecko" {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            format!(
                "Route gecko-bidi requires a Gecko host (cached engine: {})",
                req.engine
            ),
        ));
    }
    let canon_exe = injectra_platform_common::normalize_canonical_path(req.executable)
        .unwrap_or_else(|_| req.executable.to_path_buf());

    if let DataDirPolicy::UserProfile {
        allow_attach_running,
    } = req.data_policy
    {
        if *allow_attach_running {
            let found = discover_running_endpoints_for_executable(req.app, &canon_exe)?;
            let (main_candidates, active_cdp_ports, active_bidi_ports) = (
                found.main_candidates,
                found.active_cdp_ports,
                found.active_bidi_ports,
            );
            let active_ports = if req.route == "gecko-bidi" {
                &active_bidi_ports
            } else {
                &active_cdp_ports
            };
            if active_ports.len() > 1 {
                return Err(Error::prepare(
                    ErrorKind::AmbiguousTarget,
                    format!(
                        "Multiple active {} debugging ports matched {}: {:?}; specify an explicit port or stop extra instances",
                        req.route,
                        req.app.display(),
                        active_ports
                    ),
                ));
            }
            if let Some(&active_port) = active_ports.first() {
                let matched_pid = main_candidates
                    .iter()
                    .find(|c| {
                        c.remote_debugging_port == Some(active_port)
                            || (req.route == "gecko-bidi" && c.bidi_ready)
                            || (req.route == "cdp" && c.cdp_ready)
                    })
                    .map(|c| c.pid);
                return Ok(AcquiredSession::retained(AcquiredSessionDescriptor {
                    route: req.route.to_owned(),
                    backend: req.route.to_owned(),
                    pid: matched_pid,
                    port: Some(active_port),
                    session_file: None,
                    executable: canon_exe,
                    user_data_dir: None,
                    log_file: None,
                    spawned_new_process: false,
                    ready: true,
                }));
            }
            if !main_candidates.is_empty() {
                return Err(Error::prepare(
                    ErrorKind::Connection,
                    format!(
                        "Target application already has {} running main process(es) without an attachable {} endpoint; refusing to terminate or overwrite the user's running instance",
                        main_candidates.len(),
                        req.route
                    ),
                ));
            }
        } else {
            if req.route == "cdp" && req.host_family == HostFamily::Cef && is_jcef_host(req.app) {
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    JCEF_LAUNCH_UNSUPPORTED_MSG,
                ));
            }
            let found = discover_running_endpoints_for_executable(req.app, &canon_exe)?;
            if !found.main_candidates.is_empty() {
                return Err(Error::prepare(
                    ErrorKind::Connection,
                    format!(
                        "Target application already has {} running main process(es) without an attachable {} endpoint; refusing to terminate or overwrite the user's running instance",
                        found.main_candidates.len(),
                        req.route
                    ),
                ));
            }
        }
    }

    // Fail closed on JCEF cold-spawn BEFORE allocating ephemeral ports or sandbox directories.
    let is_jcef = req.route == "cdp" && req.host_family == HostFamily::Cef && is_jcef_host(req.app);
    if is_jcef {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            JCEF_LAUNCH_UNSUPPORTED_MSG,
        ));
    }
    let port = resolve_requested_port(req.requested_port)?;
    let plan = launch_plan_for_host(
        canon_exe.clone(),
        req.host_family,
        req.engine,
        is_jcef,
        port,
    )?;
    let user_data_abs = match req.data_policy {
        DataDirPolicy::UserProfile { .. } => None,
        DataDirPolicy::IsolatedSandbox { dir: Some(dir) } => {
            fs::create_dir_all(dir)?;
            Some(injectra_platform_common::normalize_canonical_path(dir)?)
        }
        DataDirPolicy::IsolatedSandbox { dir: None } => Some(unique_sandbox_profile_dir()?),
    };
    if req.host_family == HostFamily::QtWebEngine
        && let Some(dir) = user_data_abs.as_deref()
    {
        ensure_qtwebengine_sandbox_dirs(dir);
    }
    let (cmd, _final_args) = prepare_loopback_command(
        &plan,
        req.host_family,
        req.engine,
        req.route,
        user_data_abs.as_deref(),
        req.extra_args,
        req.extra_env,
    );
    let temporary = owns_temporary(req.data_policy, req.extra_args);
    let (child, confirmed_port, log_path) = spawn_and_wait_loopback(
        cmd,
        &plan.executable,
        req.route,
        port,
        user_data_abs.as_deref(),
        req.wait_ms,
        temporary,
    )?;

    Ok(AcquiredSession::launched(
        AcquiredSessionDescriptor {
            route: req.route.to_owned(),
            backend: req.route.to_owned(),
            pid: Some(child.id()),
            port: Some(confirmed_port),
            session_file: None,
            executable: plan.executable,
            user_data_dir: user_data_abs,
            log_file: Some(log_path),
            spawned_new_process: true,
            ready: true,
        },
        temporary.then_some(child),
    ))
}

pub fn launch_loopback_session(
    app: &Path,
    route: &str,
    requested_port: Option<u16>,
    user_data_dir: Option<&Path>,
    extra_args: &[String],
    wait_ms: u64,
) -> Result<Value> {
    if route != "cdp" && route != "gecko-bidi" {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            format!("Unsupported loopback session launch route: {route}"),
        ));
    }
    let canonical_app = injectra_platform_common::normalize_canonical_path(app)?;
    let report = inspect_app(&canonical_app, None)?;

    if route == "gecko-bidi" && report.engine != "gecko" {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            format!(
                "Route gecko-bidi requires a Gecko host (detected engine: {})",
                report.engine
            ),
        ));
    }
    if route == "cdp"
        && !report
            .routes
            .iter()
            .any(|r| r.route == "cdp" && r.supported)
    {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            format!(
                "Target engine ({}) does not support CDP loopback launch",
                report.engine
            ),
        ));
    }
    if route == "cdp" && report.is_jcef() {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            JCEF_LAUNCH_UNSUPPORTED_MSG,
        ));
    }

    if user_data_dir.is_none()
        && let Ok(found) =
            discover_running_endpoints_for_executable(&canonical_app, &report.executable)
        && !found.main_candidates.is_empty()
    {
        return Err(Error::prepare(
            ErrorKind::Connection,
            format!(
                "Target application already has {} running main process(es) (active CDP ports: {:?}, active BiDi ports: {:?}); pass an isolated --user-data-dir to avoid interfering with the user's running instance",
                found.main_candidates.len(),
                found.active_cdp_ports,
                found.active_bidi_ports
            ),
        ));
    }

    let port = resolve_requested_port(requested_port)?;
    let plan = launch_plan_for_host(
        report.executable.clone(),
        report.host_family,
        report.engine,
        report.is_jcef(),
        port,
    )?;
    let user_data_abs = if let Some(dir) = user_data_dir {
        fs::create_dir_all(dir)?;
        let abs = injectra_platform_common::normalize_canonical_path(dir)?;
        if report.host_family == HostFamily::QtWebEngine {
            ensure_qtwebengine_sandbox_dirs(&abs);
        }
        Some(abs)
    } else {
        None
    };
    let empty_env = BTreeMap::new();
    let (cmd, final_args) = prepare_loopback_command(
        &plan,
        report.host_family,
        report.engine,
        route,
        user_data_abs.as_deref(),
        extra_args,
        &empty_env,
    );
    let (child, confirmed_port, log_path) = spawn_and_wait_loopback(
        cmd,
        &plan.executable,
        route,
        port,
        user_data_abs.as_deref(),
        wait_ms,
        false,
    )?;

    Ok(json!({
        "pid": child.id(),
        "route": route,
        "port": confirmed_port,
        "executable": plan.executable,
        "arguments": final_args,
        "user_data_dir": user_data_abs,
        "log_file": log_path,
        "ready": true,
    }))
}
