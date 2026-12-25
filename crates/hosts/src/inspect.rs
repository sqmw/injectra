//! Cross-host read-only architecture detection, route assessment and launch planning.
mod binary_scan;
mod detectors;
pub(crate) mod evidence;
mod launch_plan;
mod routes;

use crate::{
    LaunchPlan,
    asar_probe::PackageSummary,
    fingerprint::{ExeDigest, HostFingerprint},
};
use detectors::HostDetectorRegistry;
use evidence::HostEvidence;
use injectra_core::{Error, ErrorKind, Result};
pub(crate) use launch_plan::launch_plan_for_host;
pub use routes::RouteAssessment;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HostFamily {
    Electron,
    Nwjs,
    Cef,
    #[serde(rename = "qtwebengine")]
    QtWebEngine,
    CustomChromium,
    Gecko,
    SystemWebview,
}

#[derive(Debug, Clone, Serialize)]
pub struct InspectionReport {
    pub target_path: PathBuf,
    pub platform_format: &'static str,
    pub executable: PathBuf,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternate_executables: Vec<PathBuf>,
    pub host_family: HostFamily,
    pub engine: &'static str,
    pub detected_components: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<PackageSummary>,
    pub host_fingerprint: HostFingerprint,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exe_digest: Option<ExeDigest>,
    pub routes: Vec<RouteAssessment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_plan: Option<LaunchPlan>,
}

pub fn inspect_app(path: &Path, port: Option<u16>) -> Result<InspectionReport> {
    if port == Some(0) {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugging port must be nonzero",
        ));
    }
    let canonical = injectra_platform_common::normalize_canonical_path(path)?;
    if cfg!(target_os = "macos")
        && injectra_platform_macos::find_enclosing_app_bundle(&canonical).is_some()
    {
        let info = injectra_platform_macos::inspect_app(&canonical)?;
        let mut evidence = HostEvidence::from_macos(&info);
        let mut report =
            HostDetectorRegistry::for_evidence(&evidence).detect(&mut evidence, port)?;
        if let Some(digest) = &mut report.exe_digest {
            digest.companions = Some(crate::companions::macos(&info)?);
        }
        return Ok(report);
    }
    let layout = injectra_platform_windows::inspect_layout(&canonical)?;
    let mut evidence = HostEvidence::from_directory(&canonical, &layout);
    let mut report = HostDetectorRegistry::for_evidence(&evidence).detect(&mut evidence, port)?;
    if let Some(digest) = &mut report.exe_digest {
        digest.companions = Some(crate::companions::directory(&layout)?);
    }
    Ok(report)
}

#[cfg(test)]
mod tests;
