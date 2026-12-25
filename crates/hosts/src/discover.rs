//! Running process & engine auto-discovery, V8 target resolution, and controlled loopback launch.
use crate::{
    AcquiredSession, HostFamily, InspectionReport, LaunchPlan,
    acquire::{AcquiredSessionDescriptor, DataDirPolicy},
    inspect::launch_plan_for_host,
    inspect_app,
    ownership::{launch_failure, owns_temporary},
};
use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_windows::pe::inspect_pe;
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct RawProcess {
    pid: u32,
    parent_pid: Option<u32>,
    executable: PathBuf,
    command_line: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredProcess {
    pub pid: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_pid: Option<u32>,
    pub executable: PathBuf,
    pub role: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_debugging_port: Option<u16>,
    pub cdp_ready: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub v8_modules: Vec<PathBuf>,
    pub web_engine_loaded: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessDiscoveryReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_family: Option<HostFamily>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<&'static str>,
    pub host_stage: &'static str,
    pub active_cdp_ports: Vec<u16>,
    pub main_candidates: Vec<DiscoveredProcess>,
    pub auxiliary_count: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disk_v8_modules: Vec<PathBuf>,
    pub recommended_routes: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedWindowsV8Target {
    pub pid: u32,
    pub exe: PathBuf,
    pub module: Option<PathBuf>,
}

fn enumerate_processes() -> Result<Vec<RawProcess>> {
    #[cfg(target_os = "macos")]
    {
        Ok(injectra_platform_macos::list_running_processes()?
            .into_iter()
            .map(|p| RawProcess {
                pid: p.pid,
                parent_pid: p.parent_pid,
                executable: p.executable,
                command_line: p.command_line,
            })
            .collect())
    }
    #[cfg(windows)]
    {
        Ok(injectra_platform_windows::list_running_processes()?
            .into_iter()
            .map(|p| RawProcess {
                pid: p.pid,
                parent_pid: p.parent_pid,
                executable: p.executable,
                command_line: p.command_line,
            })
            .collect())
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        Err(Error::prepare(
            ErrorKind::Unsupported,
            "running process discovery is supported on macOS and Windows hosts only",
        ))
    }
}

fn norm_key(path: &Path) -> String {
    let canonical = injectra_platform_windows::normalize_canonical_path(path)
        .unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy();
    if cfg!(windows) {
        text.replace('/', "\\").to_ascii_lowercase()
    } else {
        text.into_owned()
    }
}

fn path_within_root(proc_exe: &Path, root: &Path) -> bool {
    let p_key = norm_key(proc_exe);
    let r_key = norm_key(root);
    if root.is_file() {
        return p_key == r_key;
    }
    let sep = if cfg!(windows) { '\\' } else { '/' };
    let r_trimmed = r_key.trim_end_matches(['/', '\\']);
    if p_key == r_trimmed {
        return true;
    }
    let prefix = format!("{r_trimmed}{sep}");
    p_key.starts_with(&prefix)
}

fn is_auxiliary_process(proc: &RawProcess) -> bool {
    let cmd = &proc.command_line;
    if cmd.contains("--type=") || cmd.contains("--type ") {
        return true;
    }
    let exe_str = proc.executable.to_string_lossy();
    if cfg!(target_os = "macos")
        && (exe_str.contains("Helper.app/")
            || exe_str.contains("Helper (")
            || exe_str.ends_with("/crashpad_handler"))
    {
        return true;
    }
    injectra_platform_windows::is_auxiliary_exe_path(&proc.executable)
}

fn extract_flag_value(command_line: &str, flag: &str) -> Option<String> {
    let eq_prefix = format!("{flag}=");
    if let Some(pos) = command_line.find(&eq_prefix) {
        let rest = &command_line[pos + eq_prefix.len()..];
        let val = if let Some(quoted) = rest.strip_prefix('"') {
            quoted.split('"').next().unwrap_or_default()
        } else if let Some(quoted) = rest.strip_prefix('\'') {
            quoted.split('\'').next().unwrap_or_default()
        } else {
            rest.split_whitespace().next().unwrap_or_default()
        };
        if !val.is_empty() {
            return Some(val.to_owned());
        }
    }
    let sp_prefix = format!("{flag} ");
    if let Some(pos) = command_line.find(&sp_prefix) {
        let rest = command_line[pos + sp_prefix.len()..].trim_start();
        let val = if let Some(quoted) = rest.strip_prefix('"') {
            quoted.split('"').next().unwrap_or_default()
        } else if let Some(quoted) = rest.strip_prefix('\'') {
            quoted.split('\'').next().unwrap_or_default()
        } else {
            rest.split_whitespace().next().unwrap_or_default()
        };
        if !val.is_empty() && !val.starts_with('-') {
            return Some(val.to_owned());
        }
    }
    None
}

fn read_devtools_active_port(user_data_dir: &Path) -> Option<u16> {
    let content = fs::read_to_string(user_data_dir.join("DevToolsActivePort")).ok()?;
    let first = content.lines().next()?.trim();
    first.parse::<u16>().ok().filter(|&p| p > 0)
}

pub(crate) fn extract_cdp_port(command_line: &str) -> Option<u16> {
    if let Some(raw) = extract_flag_value(command_line, "--remote-debugging-port")
        && let Ok(port) = raw.parse::<u16>()
        && port > 0
    {
        return Some(port);
    }
    if let Some(dir) = extract_flag_value(command_line, "--user-data-dir") {
        return read_devtools_active_port(Path::new(&dir));
    }
    None
}

pub(crate) fn is_cdp_endpoint_ready(port: u16) -> bool {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
    if stream
        .write_all(b"GET /json/version HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut buf = [0u8; 256];
    let Ok(n) = stream.read(&mut buf) else {
        return false;
    };
    let head = String::from_utf8_lossy(&buf[..n]);
    head.starts_with("HTTP/1.") && head.contains(" 200 ")
}

fn infer_app_root_from_exe(exe: &Path) -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        for ancestor in exe.ancestors() {
            if ancestor.extension().and_then(|s| s.to_str()) == Some("app") {
                return ancestor.to_path_buf();
            }
        }
    }
    let Some(parent) = exe.parent() else {
        return exe.to_path_buf();
    };
    // Step up once from versioned subdirectories (e.g. app-1.17.0 or versions/9.9.37-54395) if a PE root exists above.
    if let Some(grandparent) = parent.parent()
        && let Some(dir_name) = parent.file_name().and_then(|s| s.to_str())
        && (dir_name.starts_with("app-")
            || dir_name.chars().next().is_some_and(|c| c.is_ascii_digit()))
    {
        return grandparent.to_path_buf();
    }
    parent.to_path_buf()
}

fn detect_loaded_engine_state(
    pid: u32,
    exe: &Path,
    disk_v8_modules: &[PathBuf],
    report: Option<&InspectionReport>,
) -> (Vec<PathBuf>, bool) {
    #[cfg(windows)]
    {
        let disk_keys: Vec<String> = disk_v8_modules.iter().map(|p| norm_key(p)).collect();
        let loaded = injectra_platform_windows::list_process_modules(pid).unwrap_or_default();
        let mut v8_modules = Vec::new();
        let mut engine_loaded = false;
        let exe_dir = exe.parent().map(norm_key).unwrap_or_default();

        for mod_path in &loaded {
            let key = norm_key(mod_path);
            let name_lower = mod_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if matches!(
                name_lower.as_str(),
                "libcef.dll"
                    | "webview2loader.dll"
                    | "embeddedbrowserwebview.dll"
                    | "nw.dll"
                    | "xul.dll"
                    | "node.dll"
                    | "qt6webenginecore.dll"
                    | "qt5webenginecore.dll"
            ) {
                engine_loaded = true;
            }
            if disk_keys.contains(&key) {
                engine_loaded = true;
                if !v8_modules.iter().any(|existing| existing == mod_path) {
                    v8_modules.push(mod_path.clone());
                }
            } else if !exe_dir.is_empty()
                && key.starts_with(&exe_dir)
                && inspect_pe(mod_path).is_some_and(|s| s.exports_msvc_v8)
            {
                engine_loaded = true;
                if !v8_modules.iter().any(|existing| existing == mod_path) {
                    v8_modules.push(mod_path.clone());
                }
            }
        }
        // Fallback: some Windows builds fail EnumProcessModules on WOW64/protected queries, while executable itself exports V8.
        if !engine_loaded
            && report.is_some_and(|r| {
                matches!(
                    r.host_family,
                    HostFamily::Electron | HostFamily::Nwjs | HostFamily::CustomChromium
                )
            })
            && inspect_pe(exe).is_some_and(|s| s.exports_msvc_v8)
        {
            engine_loaded = true;
            v8_modules.push(exe.to_path_buf());
        }
        (v8_modules, engine_loaded)
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (exe, disk_v8_modules);
        let mapped = injectra_platform_macos::list_process_mapped_files(pid);
        let engine_loaded = detect_macos_web_engine_loaded(&mapped)
            || report.is_some_and(|r| {
                matches!(
                    r.host_family,
                    HostFamily::Electron
                        | HostFamily::Nwjs
                        | HostFamily::CustomChromium
                        | HostFamily::Gecko
                )
            });
        (Vec::new(), engine_loaded)
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = (pid, exe, disk_v8_modules, report);
        (Vec::new(), false)
    }
}

#[cfg(target_os = "macos")]
fn is_macos_web_engine_mapped_file(path: &Path) -> bool {
    let s = path.to_string_lossy();
    s.contains("Electron Framework.framework")
        || s.contains("Chromium Embedded Framework.framework")
        || s.contains("nwjs Framework.framework")
        || s.contains("QtWebEngineCore.framework")
        || s.contains("WebKit.framework")
        || s.ends_with("/XUL")
}

#[cfg(target_os = "macos")]
fn detect_macos_web_engine_loaded(mapped: &[PathBuf]) -> bool {
    mapped.iter().any(|p| is_macos_web_engine_mapped_file(p))
}

#[allow(clippy::too_many_arguments)]
fn collect_process_candidates(
    processes: &[RawProcess],
    target_path: Option<&Path>,
    pid: Option<u32>,
    extra_exe: Option<&Path>,
    disk_v8_modules: &[PathBuf],
    inspection: Option<&InspectionReport>,
    check_engine_modules: bool,
) -> (Vec<DiscoveredProcess>, Vec<u16>, usize) {
    let mut matched: Vec<&RawProcess> = Vec::new();
    if let Some(target_pid) = pid {
        if let Some(exact) = processes.iter().find(|p| p.pid == target_pid) {
            matched.push(exact);
            if is_auxiliary_process(exact)
                && let Some(parent_pid) = exact.parent_pid
                && let Some(parent) = processes.iter().find(|p| p.pid == parent_pid)
            {
                matched.push(parent);
            }
        }
    } else if let Some(root) = target_path {
        let extra_key = extra_exe.map(norm_key);
        for proc in processes {
            if path_within_root(&proc.executable, root)
                || extra_key
                    .as_ref()
                    .is_some_and(|key| norm_key(&proc.executable) == *key)
            {
                matched.push(proc);
            }
        }
    }

    let mut main_candidates = Vec::new();
    let mut auxiliary_count = 0usize;
    let mut active_cdp_ports = Vec::new();

    for proc in matched {
        let aux = is_auxiliary_process(proc);
        let debug_port = extract_cdp_port(&proc.command_line);
        let cdp_ready = debug_port.is_some_and(is_cdp_endpoint_ready);
        if cdp_ready
            && let Some(port) = debug_port
            && !active_cdp_ports.contains(&port)
        {
            active_cdp_ports.push(port);
        }
        if aux {
            auxiliary_count += 1;
            continue;
        }
        let (v8_modules, mut web_engine_loaded) = if check_engine_modules {
            detect_loaded_engine_state(proc.pid, &proc.executable, disk_v8_modules, inspection)
        } else {
            (Vec::new(), false)
        };
        if cdp_ready {
            web_engine_loaded = true;
        }
        main_candidates.push(DiscoveredProcess {
            pid: proc.pid,
            parent_pid: proc.parent_pid,
            executable: proc.executable.clone(),
            role: "main",
            remote_debugging_port: debug_port,
            cdp_ready,
            v8_modules,
            web_engine_loaded,
        });
    }

    (main_candidates, active_cdp_ports, auxiliary_count)
}

pub fn discover_running_for_executable(
    app: &Path,
    executable: &Path,
) -> Result<(Vec<DiscoveredProcess>, Vec<u16>, usize)> {
    let processes = enumerate_processes()?;
    let canonical_app = injectra_platform_windows::normalize_canonical_path(app)?;
    Ok(collect_process_candidates(
        &processes,
        Some(&canonical_app),
        None,
        Some(executable),
        &[],
        None,
        false,
    ))
}

pub fn discover_running(app: Option<&Path>, pid: Option<u32>) -> Result<ProcessDiscoveryReport> {
    if app.is_none() && pid.is_none() {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "either --app or --pid is required for session discover",
        ));
    }

    let processes = enumerate_processes()?;
    let target_path = if let Some(app_path) = app {
        Some(injectra_platform_windows::normalize_canonical_path(
            app_path,
        )?)
    } else if let Some(target_pid) = pid {
        processes
            .iter()
            .find(|p| p.pid == target_pid)
            .map(|p| infer_app_root_from_exe(&p.executable))
    } else {
        None
    };

    let inspection = target_path
        .as_deref()
        .and_then(|p| inspect_app(p, None).ok());
    let disk_v8_modules = target_path
        .as_deref()
        .and_then(|p| {
            if cfg!(windows) {
                injectra_platform_windows::find_v8_modules(p).ok()
            } else {
                None
            }
        })
        .unwrap_or_default();

    let (main_candidates, active_cdp_ports, auxiliary_count) = collect_process_candidates(
        &processes,
        target_path.as_deref(),
        pid,
        inspection.as_ref().map(|r| r.executable.as_path()),
        &disk_v8_modules,
        inspection.as_ref(),
        true,
    );

    let host_stage = if main_candidates.is_empty() {
        "not_running"
    } else if !active_cdp_ports.is_empty() {
        "web_ready_cdp"
    } else if main_candidates.iter().any(|c| c.web_engine_loaded) {
        "web_engine_loaded"
    } else if inspection.is_some() {
        "native_pre_webview"
    } else {
        "web_engine_loaded"
    };

    let mut recommended_routes = Vec::new();
    if let Some(ref rep) = inspection {
        for r in &rep.routes {
            if r.supported && !recommended_routes.contains(&r.route) {
                recommended_routes.push(r.route);
            }
        }
    }
    if !disk_v8_modules.is_empty() && !recommended_routes.contains(&"windows-v8") {
        recommended_routes.push("windows-v8");
    }

    Ok(ProcessDiscoveryReport {
        target_path,
        host_family: inspection.as_ref().map(|r| r.host_family),
        engine: inspection.as_ref().map(|r| r.engine),
        host_stage,
        active_cdp_ports,
        main_candidates,
        auxiliary_count,
        disk_v8_modules,
        recommended_routes,
    })
}

pub fn resolve_windows_v8_target(
    app: Option<&Path>,
    pid: Option<u32>,
    exe: Option<&Path>,
    module: Option<&Path>,
) -> Result<ResolvedWindowsV8Target> {
    if app.is_none() && pid.is_none() {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "either --app or --pid is required for attach-v8",
        ));
    }

    // Legacy explicit --pid + --exe fast path: preserve exact identity, only auto-filling module if omitted.
    if let (Some(pid_val), Some(exe_path)) = (pid, exe) {
        if pid_val == 0 {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Target PID must be nonzero",
            ));
        }
        let exe_canon = injectra_platform_windows::normalize_canonical_path(exe_path)
            .unwrap_or_else(|_| exe_path.to_path_buf());
        let resolved_module = if let Some(explicit_mod) = module {
            Some(explicit_mod.to_path_buf())
        } else if inspect_pe(&exe_canon).is_some_and(|s| s.exports_msvc_v8) {
            None
        } else {
            let root = app
                .map(Path::to_path_buf)
                .unwrap_or_else(|| infer_app_root_from_exe(&exe_canon));
            injectra_platform_windows::find_v8_modules(&root)
                .ok()
                .and_then(|mods| mods.into_iter().next())
        };
        return Ok(ResolvedWindowsV8Target {
            pid: pid_val,
            exe: exe_canon,
            module: resolved_module,
        });
    }

    let report = discover_running(app, pid)?;
    if report.main_candidates.is_empty() {
        return Err(Error::prepare(
            ErrorKind::TargetNotFound,
            format!(
                "No running main process found for {}; pass a running --pid or launch the app first (auxiliary child count: {})",
                app.map(|p| p.display().to_string())
                    .or_else(|| pid.map(|v| format!("PID {v}")))
                    .unwrap_or_default(),
                report.auxiliary_count
            ),
        ));
    }
    if report.main_candidates.len() > 1 {
        let candidates: Vec<String> = report
            .main_candidates
            .iter()
            .map(|c| format!("pid={} ({})", c.pid, c.executable.display()))
            .collect();
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            format!(
                "Multiple running main instances matched; rerun with --pid from candidates: [{}]",
                candidates.join(", ")
            ),
        ));
    }

    let candidate = &report.main_candidates[0];
    let resolved_module = if let Some(explicit_mod) = module {
        Some(explicit_mod.to_path_buf())
    } else if let Some(loaded_mod) = candidate.v8_modules.first() {
        Some(loaded_mod.clone())
    } else if let Some(disk_mod) = report.disk_v8_modules.first() {
        Some(disk_mod.clone())
    } else {
        let root = app
            .map(Path::to_path_buf)
            .unwrap_or_else(|| infer_app_root_from_exe(&candidate.executable));
        injectra_platform_windows::find_v8_modules(&root)
            .ok()
            .and_then(|mods| mods.into_iter().next())
    };

    Ok(ResolvedWindowsV8Target {
        pid: candidate.pid,
        exe: candidate.executable.clone(),
        module: resolved_module,
    })
}

fn allocate_loopback_port() -> Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    Ok(listener.local_addr()?.port())
}

fn session_log_path(prefix: &str) -> Result<PathBuf> {
    let base = std::env::temp_dir().join("injectra-sessions");
    fs::create_dir_all(&base)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Ok(base.join(format!("{prefix}-{nanos}.log")))
}

fn is_tcp_loopback_open(port: u16) -> bool {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(150)).is_ok()
}

fn parse_bidi_log_port(log_path: &Path) -> Option<u16> {
    let text = fs::read_to_string(log_path).ok()?;
    let marker = "WebDriver BiDi listening on ws://127.0.0.1:";
    let pos = text.rfind(marker)?;
    let digits: String = text[pos + marker.len()..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<u16>().ok().filter(|&p| p > 0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitStage {
    WebReadyCdp,
    WebEngineLoaded,
}

impl WaitStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WebReadyCdp => "web_ready_cdp",
            Self::WebEngineLoaded => "web_engine_loaded",
        }
    }

    fn satisfied_by(self, stage: &str) -> bool {
        match self {
            Self::WebReadyCdp => stage == "web_ready_cdp",
            Self::WebEngineLoaded => matches!(stage, "web_engine_loaded" | "web_ready_cdp"),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct WaitDiscoveryReport {
    pub reached_stage: &'static str,
    pub elapsed_ms: u64,
    pub transitions: Vec<String>,
    pub report: ProcessDiscoveryReport,
}

pub fn wait_for_host_stage(
    app: Option<&Path>,
    pid: Option<u32>,
    target_stage: WaitStage,
    wait_ms: u64,
    poll_ms: u64,
) -> Result<WaitDiscoveryReport> {
    if app.is_none() && pid.is_none() {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "either --app or --pid is required for session wait",
        ));
    }
    let started = Instant::now();
    let deadline = started + Duration::from_millis(wait_ms);
    let interval = Duration::from_millis(poll_ms.clamp(50, 5000));
    let mut transitions = Vec::new();

    loop {
        let report = discover_running(app, pid)?;
        let last_stage = report.host_stage;
        if transitions.last().map(String::as_str) != Some(report.host_stage) {
            transitions.push(report.host_stage.to_owned());
        }
        if target_stage.satisfied_by(report.host_stage) {
            return Ok(WaitDiscoveryReport {
                reached_stage: report.host_stage,
                elapsed_ms: started.elapsed().as_millis() as u64,
                transitions,
                report,
            });
        }
        if pid.is_some() && report.main_candidates.is_empty() {
            return Err(Error::prepare(
                ErrorKind::TargetNotFound,
                format!(
                    "Target PID exited before reaching {} (transitions: {})",
                    target_stage.as_str(),
                    transitions.join(" -> ")
                ),
            ));
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(Error::prepare(
                ErrorKind::Timeout,
                format!(
                    "Timed out after {}ms waiting for stage {} (last stage: {}, transitions: {})",
                    wait_ms,
                    target_stage.as_str(),
                    last_stage,
                    transitions.join(" -> ")
                ),
            ));
        }
        thread::sleep((deadline - now).min(interval));
    }
}

fn unique_sandbox_profile_dir() -> Result<PathBuf> {
    let base = std::env::temp_dir().join("injectra-profiles");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    fs::create_dir_all(&base)?;
    let dir = base.join(format!("profile-{}-{nanos}", std::process::id()));
    fs::create_dir(&dir)?;
    injectra_platform_windows::normalize_canonical_path(&dir)
}

pub(crate) fn prepare_loopback_command(
    plan: &LaunchPlan,
    engine: &str,
    route: &str,
    user_data_abs: Option<&Path>,
    extra_args: &[String],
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
            } else {
                final_args.push(format!("--user-data-dir={}", dir.display()));
            }
        }
    }
    for (k, v) in &plan.environment {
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

#[allow(clippy::too_many_arguments)]
pub fn acquire_managed_loopback(
    app: &Path,
    executable: &Path,
    host_family: HostFamily,
    engine: &str,
    route: &str,
    requested_port: Option<u16>,
    data_policy: &DataDirPolicy,
    extra_args: &[String],
    wait_ms: u64,
) -> Result<AcquiredSession> {
    if route != "cdp" && route != "gecko-bidi" {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            format!("Unsupported loopback session launch route: {route}"),
        ));
    }
    if route == "gecko-bidi" && engine != "gecko" {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            format!("Route gecko-bidi requires a Gecko host (cached engine: {engine})"),
        ));
    }
    let canon_exe = injectra_platform_windows::normalize_canonical_path(executable)
        .unwrap_or_else(|_| executable.to_path_buf());

    let user_data_abs = match data_policy {
        DataDirPolicy::UserProfile {
            allow_attach_running,
        } => {
            let (main_candidates, active_cdp_ports, _aux) =
                discover_running_for_executable(app, &canon_exe)?;
            if route == "cdp" && *allow_attach_running {
                if active_cdp_ports.len() > 1 {
                    return Err(Error::prepare(
                        ErrorKind::AmbiguousTarget,
                        format!(
                            "Multiple active CDP debugging ports matched {}: {:?}; specify an explicit port or stop extra instances",
                            app.display(),
                            active_cdp_ports
                        ),
                    ));
                }
                if let Some(&active_port) = active_cdp_ports.first() {
                    let matched_pid = main_candidates
                        .iter()
                        .find(|c| c.remote_debugging_port == Some(active_port) || c.cdp_ready)
                        .map(|c| c.pid);
                    return Ok(AcquiredSession::retained(AcquiredSessionDescriptor {
                        route: route.to_owned(),
                        backend: route.to_owned(),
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
            }
            if !main_candidates.is_empty() {
                return Err(Error::prepare(
                    ErrorKind::Connection,
                    format!(
                        "Target application already has {} running main process(es) without an attachable {route} endpoint; refusing to terminate or overwrite the user's running instance",
                        main_candidates.len()
                    ),
                ));
            }
            None
        }
        DataDirPolicy::IsolatedSandbox { dir: Some(dir) } => {
            fs::create_dir_all(dir)?;
            Some(injectra_platform_windows::normalize_canonical_path(dir)?)
        }
        DataDirPolicy::IsolatedSandbox { dir: None } => Some(unique_sandbox_profile_dir()?),
    };

    let port = match requested_port {
        Some(0) => {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "debugging port must be nonzero",
            ));
        }
        Some(p) => p,
        None => allocate_loopback_port()?,
    };
    let plan = launch_plan_for_host(canon_exe.clone(), host_family, engine, port)?;
    let (cmd, _final_args) =
        prepare_loopback_command(&plan, engine, route, user_data_abs.as_deref(), extra_args);
    let temporary = owns_temporary(data_policy, extra_args);
    let (child, confirmed_port, log_path) = spawn_and_wait_loopback(
        cmd,
        &plan.executable,
        route,
        port,
        user_data_abs.as_deref(),
        wait_ms,
        temporary,
    )?;

    Ok(AcquiredSession::launched(
        AcquiredSessionDescriptor {
            route: route.to_owned(),
            backend: route.to_owned(),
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
    let canonical_app = injectra_platform_windows::normalize_canonical_path(app)?;
    let report = inspect_app(&canonical_app, None)?;
    if user_data_dir.is_none()
        && let Ok((main_candidates, active_cdp_ports, _)) =
            discover_running_for_executable(&canonical_app, &report.executable)
        && !main_candidates.is_empty()
    {
        return Err(Error::prepare(
            ErrorKind::Connection,
            format!(
                "Target application already has {} running main process(es) (active CDP ports: {:?}); pass an isolated --user-data-dir to avoid interfering with the user's running instance",
                main_candidates.len(),
                active_cdp_ports
            ),
        ));
    }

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

    let port = match requested_port {
        Some(0) => {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "debugging port must be nonzero",
            ));
        }
        Some(p) => p,
        None => allocate_loopback_port()?,
    };

    let plan = crate::inspect::launch_plan_for_host(
        report.executable.clone(),
        report.host_family,
        report.engine,
        port,
    )?;
    let user_data_abs = if let Some(dir) = user_data_dir {
        fs::create_dir_all(dir)?;
        Some(injectra_platform_windows::normalize_canonical_path(dir)?)
    } else {
        None
    };
    let (cmd, final_args) = prepare_loopback_command(
        &plan,
        report.engine,
        route,
        user_data_abs.as_deref(),
        extra_args,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_cdp_port_and_classifies_auxiliary_processes() {
        assert_eq!(
            extract_cdp_port("\"App.exe\" --remote-debugging-port=9229 --foo"),
            Some(9229)
        );
        assert_eq!(
            extract_cdp_port("App --remote-debugging-port 9333"),
            Some(9333)
        );
        let dir = std::env::temp_dir().join("injectra-discover-active-port-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("DevToolsActivePort"),
            "9444\n/devtools/browser/1\n",
        )
        .unwrap();
        let cmd = format!("App --user-data-dir=\"{}\"", dir.display());
        assert_eq!(extract_cdp_port(&cmd), Some(9444));
        let _ = fs::remove_dir_all(&dir);

        let renderer = RawProcess {
            pid: 2,
            parent_pid: Some(1),
            executable: PathBuf::from("/Applications/Demo.app/Contents/MacOS/Demo"),
            command_line: "/Applications/Demo.app/Contents/MacOS/Demo --type=renderer".into(),
        };
        assert!(is_auxiliary_process(&renderer));

        let main_proc = RawProcess {
            pid: 1,
            parent_pid: Some(0),
            executable: PathBuf::from("/Applications/Demo.app/Contents/MacOS/Demo"),
            command_line: "/Applications/Demo.app/Contents/MacOS/Demo".into(),
        };
        assert!(!is_auxiliary_process(&main_proc));
    }

    #[test]
    fn discover_running_requires_app_or_pid() {
        let err = discover_running(None, None).unwrap_err();
        assert_eq!(err.kind, ErrorKind::InvalidInput);
        let wait_err =
            wait_for_host_stage(None, None, WaitStage::WebReadyCdp, 100, 50).unwrap_err();
        assert_eq!(
            (wait_err.kind, wait_err.certainty),
            (
                ErrorKind::InvalidInput,
                injectra_core::Certainty::NotExecuted
            )
        );
        assert!(WaitStage::WebEngineLoaded.satisfied_by("web_ready_cdp"));
        assert!(WaitStage::WebEngineLoaded.satisfied_by("web_engine_loaded"));
        assert!(!WaitStage::WebReadyCdp.satisfied_by("web_engine_loaded"));
    }

    #[test]
    fn prepare_loopback_command_respects_user_profile_vs_isolated_sandbox() {
        let exe = PathBuf::from("/tmp/fake-app/App");
        let cdp_plan =
            launch_plan_for_host(exe.clone(), HostFamily::Electron, "chromium", 9222).unwrap();
        let (_cmd_user, args_user) =
            prepare_loopback_command(&cdp_plan, "chromium", "cdp", None, &[]);
        assert!(!args_user.iter().any(|a| a.starts_with("--user-data-dir=")));

        let sandbox_dir = PathBuf::from("/tmp/isolated-prof");
        let (_cmd_iso, args_iso) =
            prepare_loopback_command(&cdp_plan, "chromium", "cdp", Some(&sandbox_dir), &[]);
        assert!(
            args_iso
                .iter()
                .any(|a| a == &format!("--user-data-dir={}", sandbox_dir.display()))
        );

        let gecko_plan =
            launch_plan_for_host(exe.clone(), HostFamily::Gecko, "gecko", 9333).unwrap();
        let (_cmd_gu, args_gu) =
            prepare_loopback_command(&gecko_plan, "gecko", "gecko-bidi", None, &[]);
        assert!(!args_gu.iter().any(|a| a == "-profile"));
        let (_cmd_gi, args_gi) =
            prepare_loopback_command(&gecko_plan, "gecko", "gecko-bidi", Some(&sandbox_dir), &[]);
        assert_eq!(&args_gi[0], "-profile");

        let wv2_plan =
            launch_plan_for_host(exe, HostFamily::SystemWebview, "webview2", 9444).unwrap();
        let (cmd_wv2_user, args_wv2_user) =
            prepare_loopback_command(&wv2_plan, "webview2", "cdp", None, &[]);
        assert!(args_wv2_user.is_empty());
        assert!(
            !cmd_wv2_user
                .get_envs()
                .any(|(k, _)| k == "WEBVIEW2_USER_DATA_FOLDER")
        );
        let (cmd_wv2_iso, _args_wv2_iso) =
            prepare_loopback_command(&wv2_plan, "webview2", "cdp", Some(&sandbox_dir), &[]);
        assert!(cmd_wv2_iso.get_envs().any(|(k, v)| {
            k == "WEBVIEW2_USER_DATA_FOLDER" && v == Some(sandbox_dir.as_os_str())
        }));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_web_engine_detection_ignores_generic_system_frameworks() {
        let system_only = vec![
            PathBuf::from("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation"),
            PathBuf::from("/System/Library/Frameworks/AppKit.framework/Versions/C/AppKit"),
        ];
        assert!(!detect_macos_web_engine_loaded(&system_only));

        let with_qt = vec![
            PathBuf::from("/System/Library/Frameworks/AppKit.framework/Versions/C/AppKit"),
            PathBuf::from(
                "/Applications/Demo.app/Contents/Frameworks/QtWebEngineCore.framework/QtWebEngineCore",
            ),
        ];
        assert!(detect_macos_web_engine_loaded(&with_qt));
    }
}
