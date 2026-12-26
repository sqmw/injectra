//! Dual-layer host structure fingerprinting (L1 exe digest + L2 host classification stability).
use crate::{HostFamily, RouteAssessment, asar_probe::PackageSummary, inspect_app};
use injectra_core::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const HASH_CHUNK_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExeDigest {
    pub size_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified_unix_secs: Option<u64>,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companions: Option<crate::CompanionSentinel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostFingerprint {
    pub platform_format: String,
    pub host_family: HostFamily,
    pub engine: String,
    pub supported_routes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_layout: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_entry_kind: Option<String>,
    pub summary_hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FingerprintStatus {
    FastHit,
    Renewed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FingerprintCheckResult {
    pub status: FingerprintStatus,
    pub executable: PathBuf,
    pub exe_digest: ExeDigest,
    pub host_fingerprint: HostFingerprint,
    pub scanned_full_host: bool,
}

pub(crate) fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

fn canonical_summary_hash(
    platform_format: &str,
    host_family: HostFamily,
    engine: &str,
    supported_routes: &[String],
    package_layout: Option<&str>,
    package_entry_kind: Option<&str>,
) -> String {
    let canonical = serde_json::to_vec(&(
        platform_format,
        host_family,
        engine,
        supported_routes,
        package_layout,
        package_entry_kind,
    ))
    .expect("host fingerprint fields serialize");
    let digest = Sha256::digest(&canonical);
    hex_lower(&digest)
}

impl HostFingerprint {
    pub fn from_parts(
        platform_format: &str,
        host_family: HostFamily,
        engine: &str,
        routes: &[RouteAssessment],
        package: Option<&PackageSummary>,
    ) -> Self {
        let mut supported_routes: Vec<String> = routes
            .iter()
            .filter(|r| r.supported)
            .map(|r| r.route.to_owned())
            .collect();
        supported_routes.sort();
        supported_routes.dedup();
        let package_layout = package.map(|p| p.layout.to_owned());
        let package_entry_kind = package.map(|p| p.entry_kind.to_owned());
        let summary_hash = canonical_summary_hash(
            platform_format,
            host_family,
            engine,
            &supported_routes,
            package_layout.as_deref(),
            package_entry_kind.as_deref(),
        );
        Self {
            platform_format: platform_format.to_owned(),
            host_family,
            engine: engine.to_owned(),
            supported_routes,
            package_layout,
            package_entry_kind,
            summary_hash,
        }
    }

    pub fn has_valid_summary(&self) -> bool {
        self.summary_hash
            == canonical_summary_hash(
                &self.platform_format,
                self.host_family,
                &self.engine,
                &self.supported_routes,
                self.package_layout.as_deref(),
                self.package_entry_kind.as_deref(),
            )
    }

    pub fn diff_fields(&self, other: &Self) -> Vec<String> {
        let mut diffs = Vec::new();
        if self.platform_format != other.platform_format {
            diffs.push(format!(
                "platform_format ({} -> {})",
                self.platform_format, other.platform_format
            ));
        }
        if self.host_family != other.host_family {
            diffs.push(format!(
                "host_family ({:?} -> {:?})",
                self.host_family, other.host_family
            ));
        }
        if self.engine != other.engine {
            diffs.push(format!("engine ({} -> {})", self.engine, other.engine));
        }
        if self.supported_routes != other.supported_routes {
            diffs.push(format!(
                "supported_routes ({:?} -> {:?})",
                self.supported_routes, other.supported_routes
            ));
        }
        if self.package_layout != other.package_layout {
            diffs.push(format!(
                "package_layout ({:?} -> {:?})",
                self.package_layout, other.package_layout
            ));
        }
        if self.package_entry_kind != other.package_entry_kind {
            diffs.push(format!(
                "package_entry_kind ({:?} -> {:?})",
                self.package_entry_kind, other.package_entry_kind
            ));
        }
        if diffs.is_empty() && self.summary_hash != other.summary_hash {
            diffs.push("summary_hash mismatch".into());
        }
        diffs
    }
}

pub fn compute_exe_digest(executable: &Path) -> Result<ExeDigest> {
    let mut file = File::open(executable).map_err(|err| {
        Error::prepare(
            ErrorKind::Io,
            format!("Failed to open executable {}: {err}", executable.display()),
        )
    })?;
    let meta = file.metadata()?;
    let size_bytes = meta.len();
    let modified_unix_secs = meta
        .modified()
        .ok()
        .and_then(|ts| ts.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs());

    let mut hasher = Sha256::new();
    let mut buf = [0u8; HASH_CHUNK_BYTES];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(ExeDigest {
        size_bytes,
        modified_unix_secs,
        sha256: hex_lower(&hasher.finalize()),
        companions: None,
    })
}

/// Resolve the host's main executable path using lightweight layout inspection only
/// (never triggers full binary marker scanning or codesign/otool).
pub fn resolve_fast_executable(app: &Path) -> Result<PathBuf> {
    let canonical = injectra_platform_common::normalize_canonical_path(app)?;
    if cfg!(target_os = "macos")
        && injectra_platform_macos::find_enclosing_app_bundle(&canonical).is_some()
    {
        return injectra_platform_macos::resolve_executable(&canonical);
    }
    crate::inspect::reject_macos_non_bundle_app_file(&canonical)?;
    let layout = injectra_platform_windows::inspect_layout(&canonical)?;
    Ok(layout.executable)
}

pub fn verify_host_fingerprint(
    app: &Path,
    expected_exe_digest: Option<&ExeDigest>,
    expected_fingerprint: &HostFingerprint,
) -> Result<FingerprintCheckResult> {
    if !expected_fingerprint.has_valid_summary() {
        return Err(Error::prepare(
            ErrorKind::RecipeStale,
            "Cached host_fingerprint summary_hash does not match structured fields",
        ));
    }

    let canonical = injectra_platform_common::normalize_canonical_path(app)?;
    let (fast_executable, snapshot, format) = if cfg!(target_os = "macos")
        && injectra_platform_macos::find_enclosing_app_bundle(&canonical).is_some()
    {
        let info = injectra_platform_macos::inspect_app(&canonical)?;
        let snapshot = crate::companions::macos(&info);
        (info.executable, snapshot, "macos-app")
    } else {
        crate::inspect::reject_macos_non_bundle_app_file(&canonical)?;
        let layout = injectra_platform_windows::inspect_layout(&canonical)?;
        let snapshot = crate::companions::directory(&layout);
        (
            layout.executable,
            snapshot,
            if canonical.is_file() {
                "executable"
            } else {
                "directory"
            },
        )
    };
    let mut fast_digest = compute_exe_digest(&fast_executable)?;
    fast_digest.companions = snapshot.ok();

    // Old recipes or incomplete evidence must be reclassified once.
    if let Some(expected) = expected_exe_digest
        && expected_fingerprint.platform_format == format
        && expected.companions.is_some()
        && expected.companions == fast_digest.companions
        && expected.size_bytes == fast_digest.size_bytes
        && expected.sha256 == fast_digest.sha256
    {
        return Ok(FingerprintCheckResult {
            status: FingerprintStatus::FastHit,
            executable: fast_executable,
            exe_digest: fast_digest,
            host_fingerprint: expected_fingerprint.clone(),
            scanned_full_host: false,
        });
    }

    // For macOS wrapper `.app` bundles that delegate to nested `Contents/Helpers/*.app`
    // or `Contents/Applications/*.app`, rebuild nested candidates from disk (never
    // opening cached paths) so L1 FastHit still avoids full binary scanning.
    if cfg!(target_os = "macos")
        && format == "macos-app"
        && let Some(expected) = expected_exe_digest
        && expected_fingerprint.platform_format == "macos-app"
        && expected.companions.is_some()
        && let Some(outer_bundle) = injectra_platform_macos::find_enclosing_app_bundle(&canonical)
    {
        for nested_app in injectra_platform_macos::find_nested_app_bundles(&outer_bundle) {
            let Ok(nested_info) = injectra_platform_macos::inspect_app(&nested_app) else {
                continue;
            };
            let Ok(mut nested_digest) = compute_exe_digest(&nested_info.executable) else {
                continue;
            };
            nested_digest.companions =
                crate::companions::macos_nested(&outer_bundle, &nested_info).ok();
            if expected.companions == nested_digest.companions
                && expected.size_bytes == nested_digest.size_bytes
                && expected.sha256 == nested_digest.sha256
            {
                return Ok(FingerprintCheckResult {
                    status: FingerprintStatus::FastHit,
                    executable: nested_info.executable,
                    exe_digest: nested_digest,
                    host_fingerprint: expected_fingerprint.clone(),
                    scanned_full_host: false,
                });
            }
        }
    }

    // L2 structural fallback: full inspect_app checks whether injection architecture stayed compatible.
    let report = inspect_app(app, None)?;
    if report.host_fingerprint == *expected_fingerprint {
        let exe_digest = report.exe_digest.ok_or_else(|| {
            Error::prepare(ErrorKind::Io, "Host digest unavailable during revalidation")
        })?;
        return Ok(FingerprintCheckResult {
            status: FingerprintStatus::Renewed,
            executable: report.executable,
            exe_digest,
            host_fingerprint: report.host_fingerprint,
            scanned_full_host: true,
        });
    }

    let diffs = expected_fingerprint.diff_fields(&report.host_fingerprint);
    Err(Error::prepare(
        ErrorKind::RecipeStale,
        format!(
            "Host architecture fingerprint changed and is no longer compatible with cached recipe: {}",
            diffs.join(", ")
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use injectra_core::{Certainty, Phase};
    use std::fs;

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("injectra-fp-test-{label}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn verify_host_fingerprint_covers_l1_fast_hit_l2_renewed_and_stale() {
        let dir = temp_dir("electron-lifecycle");
        let app_dir = dir.join("resources/app");
        fs::create_dir_all(&app_dir).unwrap();
        fs::write(dir.join("Sample.exe"), b"MZ-electron-v1.0.0").unwrap();
        fs::write(
            app_dir.join("package.json"),
            br#"{"name":"sample","main":"main.js"}"#,
        )
        .unwrap();
        fs::write(app_dir.join("main.js"), b"console.log('ready');").unwrap();

        let initial = inspect_app(&dir, None).unwrap();
        assert!(initial.host_fingerprint.has_valid_summary());
        let initial_digest = initial.exe_digest.as_ref().unwrap();

        // L1 FastHit: identical executable skips full inspect_app scan.
        let l1 =
            verify_host_fingerprint(&dir, Some(initial_digest), &initial.host_fingerprint).unwrap();
        assert_eq!(l1.status, FingerprintStatus::FastHit);
        assert!(!l1.scanned_full_host);
        assert_eq!(l1.exe_digest.sha256, initial_digest.sha256);

        // L2 Renewed: executable changes (minor update) while host structure remains identical.
        fs::write(dir.join("Sample.exe"), b"MZ-electron-v1.0.1-patch").unwrap();
        let l2 =
            verify_host_fingerprint(&dir, Some(initial_digest), &initial.host_fingerprint).unwrap();
        assert_eq!(l2.status, FingerprintStatus::Renewed);
        assert!(l2.scanned_full_host);
        assert_ne!(l2.exe_digest.sha256, initial_digest.sha256);
        assert_eq!(l2.host_fingerprint, initial.host_fingerprint);

        // L2 RecipeStale: major update modifies executable AND switches entry to V8 bytecode .jsc.
        fs::write(dir.join("Sample.exe"), b"MZ-electron-v2.0.0-jsc").unwrap();
        fs::write(
            app_dir.join("package.json"),
            br#"{"name":"sample","main":"main.jsc"}"#,
        )
        .unwrap();
        fs::write(app_dir.join("main.jsc"), [0xde, 0xad, 0xbe, 0xef]).unwrap();
        let stale =
            verify_host_fingerprint(&dir, Some(&l2.exe_digest), &l2.host_fingerprint).unwrap_err();
        assert_eq!(stale.kind, ErrorKind::RecipeStale);
        assert_eq!(stale.phase, Phase::Prepare);
        assert_eq!(stale.certainty, Certainty::NotExecuted);
        assert!(stale.to_string().contains("package_entry_kind"));

        // Corrupted/tampered summary fails closed even before L1 passes.
        let mut tampered = initial.host_fingerprint.clone();
        tampered.engine = "webview2".into();
        let tampered_err =
            verify_host_fingerprint(&dir, Some(initial_digest), &tampered).unwrap_err();
        assert_eq!(tampered_err.kind, ErrorKind::RecipeStale);

        let _ = fs::remove_dir_all(&dir);
    }
}
