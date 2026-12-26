//! Stateless HostRecipe v1 compilation, validation, persistence, and L1/L2 verification.
use crate::{
    acquire::{AcquisitionSpec, DataDirPolicy},
    fingerprint::{
        ExeDigest, FingerprintCheckResult, FingerprintStatus, HostFingerprint,
        verify_host_fingerprint,
    },
    inspect_app,
};
use injectra_core::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const HOST_RECIPE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostRecipe {
    pub schema_version: u32,
    pub app_path: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe_digest: Option<ExeDigest>,
    pub host_fingerprint: HostFingerprint,
    pub acquire: AcquisitionSpec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecipeVerifyReport {
    pub status: FingerprintStatus,
    pub scanned_full_host: bool,
    pub executable: PathBuf,
    pub exe_digest: ExeDigest,
    pub host_fingerprint: HostFingerprint,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_recipe: Option<HostRecipe>,
}

impl HostRecipe {
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != HOST_RECIPE_SCHEMA_VERSION {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                format!(
                    "Unsupported HostRecipe schema_version {} (expected {HOST_RECIPE_SCHEMA_VERSION})",
                    self.schema_version
                ),
            ));
        }
        if self.app_path.as_os_str().is_empty() {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "HostRecipe.app_path must not be empty",
            ));
        }
        if !self.host_fingerprint.has_valid_summary() {
            return Err(Error::prepare(
                ErrorKind::RecipeStale,
                "HostRecipe.host_fingerprint summary_hash failed integrity validation",
            ));
        }
        self.acquire.validate()?;
        if let AcquisitionSpec::FridaSession { ref route, .. } = self.acquire
            && route != "electron-gadget"
            && route != "webkit"
        {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                format!("Unsupported FridaSession acquisition route: {route}"),
            ));
        }
        Ok(())
    }

    pub fn compile(app: &Path, acquire: AcquisitionSpec) -> Result<Self> {
        let canonical_app = injectra_platform_common::normalize_canonical_path(app)?;
        let report = inspect_app(&canonical_app, None)?;
        let route_name = acquire.route_name();
        let matched = report.routes.iter().find(|r| r.route == route_name);
        match matched {
            Some(assessment) if assessment.supported => {}
            Some(assessment) => {
                let reason = if assessment.blockers.is_empty() {
                    format!(
                        "Route '{route_name}' is not supported on this host (family={:?}, engine={})",
                        report.host_family, report.engine
                    )
                } else {
                    format!(
                        "Route '{route_name}' is blocked: {}",
                        assessment.blockers.join("; ")
                    )
                };
                return Err(Error::prepare(ErrorKind::Unsupported, reason));
            }
            None => {
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    format!(
                        "Route '{route_name}' is unavailable for detected host {:?} ({})",
                        report.host_family, report.engine
                    ),
                ));
            }
        }
        if report.is_jcef()
            && let AcquisitionSpec::LoopbackCdp {
                ref data_policy,
                ref extra_args,
                ref extra_env,
                ..
            } = acquire
        {
            if !matches!(
                data_policy,
                DataDirPolicy::UserProfile {
                    allow_attach_running: true
                }
            ) {
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    "JCEF hosts cannot be spawned with Chromium CDP flags or isolated --user-data-dir (reason_code: jcef_jvm_debug_property); re-compile with --data-mode user-profile (allow_attach_running=true), enable -Dide.browser.jcef.debug.port=<PORT> via JVM options or host registry, and launch the host externally before recipe run",
                ));
            }
            if !extra_args.is_empty() || !extra_env.is_empty() {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "JCEF loopback-cdp recipes are attach-only and do not spawn the host; omit --arg/--env and configure -Dide.browser.jcef.debug.port=<PORT> externally",
                ));
            }
        }
        let recipe = Self {
            schema_version: HOST_RECIPE_SCHEMA_VERSION,
            app_path: canonical_app,
            exe_digest: report.exe_digest,
            host_fingerprint: report.host_fingerprint,
            acquire,
        };
        recipe.validate()?;
        Ok(recipe)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path).map_err(|err| {
            Error::prepare(
                ErrorKind::Io,
                format!("Failed to read HostRecipe {}: {err}", path.display()),
            )
        })?;
        let recipe: Self = serde_json::from_str(&content).map_err(|err| {
            Error::prepare(
                ErrorKind::InvalidInput,
                format!("Invalid HostRecipe {}: {err}", path.display()),
            )
        })?;
        recipe.validate()?;
        Ok(recipe)
    }

    pub fn save_atomic(&self, path: &Path) -> Result<()> {
        self.validate()?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("host.recipe.json");
        let tmp_path = path.with_file_name(format!(".{file_name}.{nanos}.tmp"));
        let bytes = serde_json::to_vec_pretty(self).expect("HostRecipe serializes");
        fs::write(&tmp_path, bytes)?;
        fs::rename(&tmp_path, path)?;
        Ok(())
    }

    /// Explicit renewal may add fields unknown to an older v1 reader. Keep
    /// the original bytes under a new name before replacing that file.
    pub fn write_renewal(&self, path: &Path, updated: &HostRecipe) -> Result<()> {
        updated.validate()?;
        if Self::load(path)? != *self {
            return Err(Error::prepare(
                ErrorKind::Io,
                "Recipe changed during verification",
            ));
        }
        if self
            .exe_digest
            .as_ref()
            .and_then(|d| d.companions.as_ref())
            .is_none()
        {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let mut filename = path.as_os_str().to_owned();
            filename.push(format!(".legacy-{nonce}.bak"));
            // save_atomic replaces the original directory entry. A hard link
            // preserves permissions and never overwrites another backup.
            fs::hard_link(path, &filename).map_err(|e| {
                Error::from(e)
                    .with_context("could not keep the legacy recipe; original not replaced")
            })?;
        }
        updated.save_atomic(path)
    }

    pub fn verify(&self, app_override: Option<&Path>) -> Result<RecipeVerifyReport> {
        self.validate()?;
        let target_app = app_override.unwrap_or(&self.app_path);
        let check: FingerprintCheckResult =
            verify_host_fingerprint(target_app, self.exe_digest.as_ref(), &self.host_fingerprint)?;
        let updated_recipe = (check.status == FingerprintStatus::Renewed).then(|| {
            let updated_app = injectra_platform_common::normalize_canonical_path(target_app)
                .unwrap_or_else(|_| target_app.to_path_buf());
            Self {
                schema_version: self.schema_version,
                app_path: updated_app,
                exe_digest: Some(check.exe_digest.clone()),
                host_fingerprint: check.host_fingerprint.clone(),
                acquire: self.acquire.clone(),
            }
        });
        Ok(RecipeVerifyReport {
            status: check.status,
            scanned_full_host: check.scanned_full_host,
            executable: check.executable,
            exe_digest: check.exe_digest,
            host_fingerprint: check.host_fingerprint,
            updated_recipe,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acquire::DataDirPolicy;

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("injectra-recipe-test-{label}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn compiles_verifies_and_rejects_transient_or_unsupported_recipes() {
        let dir = temp_dir("electron");
        let app_dir = dir.join("resources/app");
        fs::create_dir_all(&app_dir).unwrap();
        fs::write(dir.join("Demo.exe"), b"MZ-demo-v1").unwrap();
        fs::write(
            app_dir.join("package.json"),
            br#"{"name":"demo","main":"main.js"}"#,
        )
        .unwrap();
        fs::write(app_dir.join("main.js"), b"console.log('hi');").unwrap();

        let err_unsupported = HostRecipe::compile(
            &dir,
            AcquisitionSpec::GeckoBidi {
                data_policy: DataDirPolicy::IsolatedSandbox { dir: None },
                extra_args: Vec::new(),
                extra_env: std::collections::BTreeMap::new(),
                executable_override: None,
                wait_ms: 5000,
            },
        )
        .unwrap_err();
        assert_eq!(err_unsupported.kind, ErrorKind::Unsupported);

        let recipe = HostRecipe::compile(
            &dir,
            AcquisitionSpec::LoopbackCdp {
                data_policy: DataDirPolicy::UserProfile {
                    allow_attach_running: true,
                },
                extra_args: Vec::new(),
                extra_env: std::collections::BTreeMap::new(),
                executable_override: None,
                wait_ms: 8000,
            },
        )
        .unwrap();
        let recipe_path = dir.join("demo.host-recipe.json");
        recipe.save_atomic(&recipe_path).unwrap();

        // Confirm serialized recipe never emits transient runtime identifiers.
        let saved_json = fs::read_to_string(&recipe_path).unwrap();
        assert!(!saved_json.contains("\"pid\""));
        assert!(!saved_json.contains("\"port\""));
        assert!(!saved_json.contains("\"target_id\""));

        let loaded = HostRecipe::load(&recipe_path).unwrap();
        let v1 = loaded.verify(None).unwrap();
        assert_eq!(v1.status, FingerprintStatus::FastHit);
        assert!(!v1.scanned_full_host);
        assert!(v1.updated_recipe.is_none());

        // Inject unknown transient field -> serde deny_unknown_fields must fail.
        let mut raw: serde_json::Value = serde_json::from_str(&saved_json).unwrap();
        raw.as_object_mut()
            .unwrap()
            .insert("port".into(), serde_json::json!(9222));
        fs::write(&recipe_path, serde_json::to_vec(&raw).unwrap()).unwrap();
        assert_eq!(
            HostRecipe::load(&recipe_path).unwrap_err().kind,
            ErrorKind::InvalidInput
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
