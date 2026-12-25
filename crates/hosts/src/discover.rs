//! Running process & engine auto-discovery, V8 target resolution, and controlled loopback launch.
mod loopback;
mod probe;
mod process;
mod v8_target;
mod wait;

use crate::{HostFamily, inspect_app};
use injectra_core::{Error, ErrorKind, Result};
pub use loopback::{LoopbackAcquireRequest, acquire_managed_loopback, launch_loopback_session};
use process::{
    ProcessMatchQuery, collect_process_candidates, enumerate_processes, infer_app_root_from_exe,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
pub use v8_target::{ResolvedWindowsV8Target, resolve_windows_v8_target};
pub use wait::{WaitDiscoveryReport, WaitStage, wait_for_host_stage};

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
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bidi_ready: bool,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_bidi_ports: Vec<u16>,
    pub main_candidates: Vec<DiscoveredProcess>,
    pub auxiliary_count: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disk_v8_modules: Vec<PathBuf>,
    pub recommended_routes: Vec<&'static str>,
}

pub(crate) struct ExecutableDiscovery {
    pub(crate) main_candidates: Vec<DiscoveredProcess>,
    pub(crate) active_cdp_ports: Vec<u16>,
    pub(crate) active_bidi_ports: Vec<u16>,
    pub(crate) auxiliary_count: usize,
}

pub(crate) fn discover_running_endpoints_for_executable(
    app: &Path,
    executable: &Path,
) -> Result<ExecutableDiscovery> {
    let processes = enumerate_processes()?;
    let canonical_app = injectra_platform_common::normalize_canonical_path(app)?;
    Ok(collect_process_candidates(
        &processes,
        &ProcessMatchQuery {
            target_path: Some(&canonical_app),
            pid: None,
            extra_exe: Some(executable),
            disk_v8_modules: &[],
            inspection: None,
            check_engine_modules: false,
            probe_listening_ports: true,
        },
    ))
}

pub fn discover_running_for_executable(
    app: &Path,
    executable: &Path,
) -> Result<(Vec<DiscoveredProcess>, Vec<u16>, usize)> {
    let found = discover_running_endpoints_for_executable(app, executable)?;
    Ok((
        found.main_candidates,
        found.active_cdp_ports,
        found.auxiliary_count,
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
        Some(injectra_platform_common::normalize_canonical_path(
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

    let found = collect_process_candidates(
        &processes,
        &ProcessMatchQuery {
            target_path: target_path.as_deref(),
            pid,
            extra_exe: inspection.as_ref().map(|r| r.executable.as_path()),
            disk_v8_modules: &disk_v8_modules,
            inspection: inspection.as_ref(),
            check_engine_modules: true,
            probe_listening_ports: true,
        },
    );
    let ExecutableDiscovery {
        main_candidates,
        active_cdp_ports,
        active_bidi_ports,
        auxiliary_count,
    } = found;

    let host_stage = if main_candidates.is_empty() {
        "not_running"
    } else if !active_cdp_ports.is_empty() {
        "web_ready_cdp"
    } else if !active_bidi_ports.is_empty() {
        "web_ready_bidi"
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
        active_bidi_ports,
        main_candidates,
        auxiliary_count,
        disk_v8_modules,
        recommended_routes,
    })
}

#[cfg(test)]
mod tests;
