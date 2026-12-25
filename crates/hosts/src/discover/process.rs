use super::{
    DiscoveredProcess, ExecutableDiscovery,
    probe::{extract_cdp_port, is_bidi_endpoint_ready, is_cdp_endpoint_ready},
};
use crate::{HostFamily, InspectionReport};
use injectra_core::Result;
#[cfg(not(any(target_os = "macos", windows)))]
use injectra_core::{Error, ErrorKind};
#[cfg(windows)]
use injectra_platform_windows::pe::inspect_pe;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RawProcess {
    pub(super) pid: u32,
    pub(super) parent_pid: Option<u32>,
    pub(super) executable: PathBuf,
    pub(super) command_line: String,
}

pub(super) struct ProcessMatchQuery<'a> {
    pub(super) target_path: Option<&'a Path>,
    pub(super) pid: Option<u32>,
    pub(super) extra_exe: Option<&'a Path>,
    pub(super) disk_v8_modules: &'a [PathBuf],
    pub(super) inspection: Option<&'a InspectionReport>,
    pub(super) check_engine_modules: bool,
    pub(super) probe_listening_ports: bool,
}

pub(super) fn enumerate_processes() -> Result<Vec<RawProcess>> {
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

fn list_process_loopback_ports(pid: u32) -> Vec<u16> {
    #[cfg(target_os = "macos")]
    {
        injectra_platform_macos::list_process_listening_loopback_ports(pid)
    }
    #[cfg(windows)]
    {
        injectra_platform_windows::list_process_listening_loopback_ports(pid)
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = pid;
        Vec::new()
    }
}

fn norm_key(path: &Path) -> String {
    let canonical = injectra_platform_common::normalize_canonical_path(path)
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

pub(super) fn is_auxiliary_process(proc: &RawProcess) -> bool {
    let cmd = &proc.command_line;
    if cmd.contains("--type=") || cmd.contains("--type ") {
        return true;
    }
    let exe_str = proc.executable.to_string_lossy();
    if cfg!(target_os = "macos")
        && (exe_str.contains("Helper.app/")
            || exe_str.contains("Helper (")
            || exe_str.ends_with("/crashpad_handler")
            || exe_str.ends_with("/QtWebEngineProcess")
            || exe_str.ends_with("/jcef_helper"))
    {
        return true;
    }
    injectra_platform_windows::is_auxiliary_exe_path(&proc.executable)
}

fn is_webview_debug_host_process(exe: &Path) -> bool {
    let lower = exe
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "msedgewebview2.exe"
            | "qtwebengineprocess"
            | "qtwebengineprocess.exe"
            | "jcef_helper"
            | "jcef_helper.exe"
    )
}

pub(super) fn infer_app_root_from_exe(exe: &Path) -> PathBuf {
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
    if let Some(grandparent) = parent.parent()
        && let Some(dir_name) = parent.file_name().and_then(|s| s.to_str())
        && (dir_name.starts_with("app-")
            || dir_name.eq_ignore_ascii_case("bin")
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
                    | "jcef.dll"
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
                        | HostFamily::QtWebEngine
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
        || s.contains("Qt6WebEngineCore.framework")
        || s.contains("Qt5WebEngineCore.framework")
        || s.contains("libQt6WebEngineCore")
        || s.contains("libQt5WebEngineCore")
        || s.contains("libjcef")
        || s.contains("libcef")
        || s.contains("WebKit.framework")
        || s.ends_with("/XUL")
}

#[cfg(target_os = "macos")]
pub(super) fn detect_macos_web_engine_loaded(mapped: &[PathBuf]) -> bool {
    mapped.iter().any(|p| is_macos_web_engine_mapped_file(p))
}

pub(super) fn collect_process_candidates(
    processes: &[RawProcess],
    query: &ProcessMatchQuery<'_>,
) -> ExecutableDiscovery {
    let mut matched: Vec<&RawProcess> = Vec::new();
    if let Some(target_pid) = query.pid {
        if let Some(exact) = processes.iter().find(|p| p.pid == target_pid) {
            matched.push(exact);
            if is_auxiliary_process(exact)
                && let Some(parent_pid) = exact.parent_pid
                && let Some(parent) = processes.iter().find(|p| p.pid == parent_pid)
            {
                matched.push(parent);
            }
        }
    } else if let Some(root) = query.target_path {
        let extra_key = query.extra_exe.map(norm_key);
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
    let mut active_bidi_ports = Vec::new();

    for proc in matched {
        let aux = is_auxiliary_process(proc);
        let mut debug_port = extract_cdp_port(&proc.command_line);
        let mut cdp_ready = false;
        let mut bidi_ready = false;

        if let Some(port) = debug_port {
            if is_cdp_endpoint_ready(port) {
                cdp_ready = true;
            } else if is_bidi_endpoint_ready(port) {
                bidi_ready = true;
            }
        }
        if !cdp_ready
            && !bidi_ready
            && query.probe_listening_ports
            && (!aux || is_webview_debug_host_process(&proc.executable))
        {
            for listen_port in list_process_loopback_ports(proc.pid).into_iter().take(8) {
                if is_cdp_endpoint_ready(listen_port) {
                    debug_port = Some(listen_port);
                    cdp_ready = true;
                    break;
                }
                if is_bidi_endpoint_ready(listen_port) {
                    debug_port = Some(listen_port);
                    bidi_ready = true;
                    break;
                }
            }
        }

        if cdp_ready
            && let Some(port) = debug_port
            && !active_cdp_ports.contains(&port)
        {
            active_cdp_ports.push(port);
        }
        if bidi_ready
            && let Some(port) = debug_port
            && !active_bidi_ports.contains(&port)
        {
            active_bidi_ports.push(port);
        }
        if aux {
            auxiliary_count += 1;
            continue;
        }
        let (v8_modules, mut web_engine_loaded) = if query.check_engine_modules {
            detect_loaded_engine_state(
                proc.pid,
                &proc.executable,
                query.disk_v8_modules,
                query.inspection,
            )
        } else {
            (Vec::new(), false)
        };
        if cdp_ready || bidi_ready {
            web_engine_loaded = true;
        }
        main_candidates.push(DiscoveredProcess {
            pid: proc.pid,
            parent_pid: proc.parent_pid,
            executable: proc.executable.clone(),
            role: "main",
            remote_debugging_port: debug_port,
            cdp_ready,
            bidi_ready,
            v8_modules,
            web_engine_loaded,
        });
    }

    ExecutableDiscovery {
        main_candidates,
        active_cdp_ports,
        active_bidi_ports,
        auxiliary_count,
    }
}
