//! Host-specific identification and read-only launch recipes.
pub mod acquire;
mod asar_probe;
mod companions;
pub use companions::CompanionSentinel;
pub mod discover;
pub mod fingerprint;
pub mod inspect;
mod ownership;
pub use ownership::AcquiredSession;
pub mod recipe;

pub use acquire::{AcquiredSessionDescriptor, AcquisitionSpec, DataDirPolicy};
pub use asar_probe::PackageSummary;
pub use discover::{
    DiscoveredProcess, LoopbackAcquireRequest, ProcessDiscoveryReport, ResolvedWindowsV8Target,
    WaitDiscoveryReport, WaitStage, acquire_managed_loopback, discover_running,
    discover_running_for_executable, launch_loopback_session, resolve_windows_v8_target,
    wait_for_host_stage,
};
pub use fingerprint::{
    ExeDigest, FingerprintCheckResult, FingerprintStatus, HostFingerprint, compute_exe_digest,
    resolve_fast_executable, verify_host_fingerprint,
};
use injectra_core::{Error, ErrorKind, Result};
pub use inspect::{HostFamily, InspectionReport, RouteAssessment, inspect_app};
pub use recipe::{HOST_RECIPE_SCHEMA_VERSION, HostRecipe, RecipeVerifyReport};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LaunchPlan {
    pub executable: PathBuf,
    pub arguments: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub environment: BTreeMap<String, String>,
    pub note: &'static str,
}

pub fn launch_plan(app: &Path, port: u16) -> Result<LaunchPlan> {
    let report = inspect_app(app, Some(port))?;
    if let Some(plan) = report.launch_plan {
        return Ok(plan);
    }
    let msg = if report.is_jcef() {
        inspect::JCEF_LAUNCH_UNSUPPORTED_MSG
    } else {
        "host architecture does not support a loopback CDP launch plan; inspect routes with inspect-app"
    };
    Err(Error::prepare(ErrorKind::Unsupported, msg))
}
