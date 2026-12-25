use super::{ProcessDiscoveryReport, discover_running};
use injectra_core::{Error, ErrorKind, Result};
use serde::Serialize;
use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};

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

    pub(super) fn satisfied_by(self, stage: &str) -> bool {
        match self {
            Self::WebReadyCdp => stage == "web_ready_cdp",
            Self::WebEngineLoaded => {
                matches!(
                    stage,
                    "web_engine_loaded" | "web_ready_cdp" | "web_ready_bidi"
                )
            }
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
