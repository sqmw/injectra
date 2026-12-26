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
pub(crate) use launch_plan::{JCEF_LAUNCH_UNSUPPORTED_MSG, launch_plan_for_host};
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

impl InspectionReport {
    pub(crate) fn is_jcef(&self) -> bool {
        self.host_family == HostFamily::Cef
            && (self.detected_components.iter().any(|c| c == "jcef")
                || self
                    .routes
                    .iter()
                    .any(|r| r.reason_codes.contains(&"jcef_jvm_debug_property")))
    }
}

/// Fast metadata-only JCEF check (no SHA-256 hashing or binary scan), used only on
/// the managed loopback cold-spawn path when `host_family == HostFamily::Cef`.
pub(crate) fn is_jcef_host(app: &Path) -> bool {
    let Ok(canonical) = injectra_platform_common::normalize_canonical_path(app) else {
        return false;
    };
    if cfg!(target_os = "macos")
        && injectra_platform_macos::find_enclosing_app_bundle(&canonical).is_some()
    {
        return injectra_platform_macos::inspect_app(&canonical)
            .is_ok_and(|info| HostEvidence::from_macos(&info).is_jcef());
    }
    if reject_macos_non_bundle_app_file(&canonical).is_err() {
        return false;
    }
    injectra_platform_windows::inspect_layout(&canonical)
        .is_ok_and(|layout| HostEvidence::from_directory(&canonical, &layout).is_jcef())
}

pub(crate) fn reject_macos_non_bundle_app_file(canonical: &Path) -> Result<()> {
    if !cfg!(target_os = "macos") || !canonical.is_file() {
        return Ok(());
    }
    let has_app_ext = canonical
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"));
    if has_app_ext || injectra_platform_macos::is_finder_alias_file(canonical) {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "Target path is a regular file (such as a macOS Finder alias), not an application bundle directory; pass the resolved .app bundle path",
        ));
    }
    Ok(())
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
        match HostDetectorRegistry::for_evidence(&evidence).detect(&mut evidence, port) {
            Ok(mut report) => {
                if let Some(digest) = &mut report.exe_digest {
                    digest.companions = Some(crate::companions::macos(&info)?);
                }
                return Ok(report);
            }
            Err(err) if err.kind == ErrorKind::Unsupported => {
                if let Some(report) = inspect_nested_macos_apps(&info.bundle_path, port)? {
                    return Ok(report);
                }
                return Err(err);
            }
            Err(err) => return Err(err),
        }
    }
    reject_macos_non_bundle_app_file(&canonical)?;
    let layout = injectra_platform_windows::inspect_layout(&canonical)?;
    let mut evidence = HostEvidence::from_directory(&canonical, &layout);
    let mut report = HostDetectorRegistry::for_evidence(&evidence).detect(&mut evidence, port)?;
    if let Some(digest) = &mut report.exe_digest {
        digest.companions = Some(crate::companions::directory(&layout)?);
    }
    Ok(report)
}

fn inspect_nested_macos_apps(
    outer_bundle: &Path,
    port: Option<u16>,
) -> Result<Option<InspectionReport>> {
    let mut fallback: Option<InspectionReport> = None;
    for nested_app in injectra_platform_macos::find_nested_app_bundles(outer_bundle) {
        let Ok(nested_info) = injectra_platform_macos::inspect_app(&nested_app) else {
            continue;
        };
        let mut nested_evidence = HostEvidence::from_macos(&nested_info);
        let Ok(mut report) =
            HostDetectorRegistry::for_evidence(&nested_evidence).detect(&mut nested_evidence, port)
        else {
            continue;
        };
        report.target_path = outer_bundle.to_path_buf();
        if let Ok(rel) = nested_info.bundle_path.strip_prefix(outer_bundle) {
            let tag = format!("nested-bundle:{}", rel.display());
            if !report.detected_components.iter().any(|c| c == &tag) {
                report.detected_components.push(tag);
            }
        }
        let mut prepare_adjusted = false;
        for route in &mut report.routes {
            if route.route == "prepare-dev" && route.supported {
                route.supported = false;
                route.blockers.push(
                    "Outer wrapper .app contains a nested app bundle; pass the inner .app directly to prepare or use a runtime route"
                        .into(),
                );
                if !route.reason_codes.contains(&"nested_app_bundle") {
                    route.reason_codes.push("nested_app_bundle");
                }
                if route.suggested_routes.is_empty() {
                    route.suggested_routes = vec!["cdp"];
                }
                prepare_adjusted = true;
            }
        }
        if prepare_adjusted {
            report.host_fingerprint = HostFingerprint::from_parts(
                report.platform_format,
                report.host_family,
                report.engine,
                &report.routes,
                report.package.as_ref(),
            );
        }
        if let Some(digest) = &mut report.exe_digest {
            digest.companions = Some(crate::companions::macos_nested(outer_bundle, &nested_info)?);
        }
        if !report.host_fingerprint.supported_routes.is_empty() {
            return Ok(Some(report));
        }
        if fallback.is_none() {
            fallback = Some(report);
        }
    }
    Ok(fallback)
}

#[cfg(test)]
mod tests;
