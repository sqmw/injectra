//! Stateless PayloadBinding v1 loading and multi-binding execution over a single WebBackend.
use crate::{PreloadOptions, execute, preload_watch, select_targets_wait};
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use injectra_web::{Bundle, TargetSelector, WebBackend};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

pub const PAYLOAD_BINDING_SCHEMA_VERSION: u32 = 1;

fn default_binding_wait_ms() -> u64 {
    10_000
}

fn default_binding_poll_ms() -> u64 {
    200
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DeliverySpec {
    Apply,
    Preload {
        #[serde(default)]
        skip_initial_apply: bool,
        #[serde(default)]
        remove_on_exit: bool,
        #[serde(default)]
        duration_ms: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ready_file: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadBinding {
    pub schema_version: u32,
    pub binding_id: String,
    pub bundle_manifest: PathBuf,
    pub selector: TargetSelector,
    #[serde(default = "default_binding_wait_ms")]
    pub wait_ms: u64,
    #[serde(default = "default_binding_poll_ms")]
    pub poll_ms: u64,
    pub deliver: DeliverySpec,
}

impl PayloadBinding {
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != PAYLOAD_BINDING_SCHEMA_VERSION {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                format!(
                    "Unsupported PayloadBinding schema_version {} (expected {PAYLOAD_BINDING_SCHEMA_VERSION})",
                    self.schema_version
                ),
            ));
        }
        if self.binding_id.trim().is_empty() {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "PayloadBinding.binding_id must not be empty",
            ));
        }
        if self.bundle_manifest.as_os_str().is_empty() {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "PayloadBinding.bundle_manifest must not be empty",
            ));
        }
        self.selector.validate()?;
        if matches!(self.deliver, DeliverySpec::Preload { .. })
            && self.selector.cardinality == injectra_web::MatchCardinality::AllMatching
        {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                format!(
                    "Preload delivery requires ExactOne cardinality for binding {}",
                    self.binding_id
                ),
            ));
        }
        Ok(())
    }

    pub fn preflight_bundle(&self) -> Result<Bundle> {
        self.validate()?;
        Bundle::load(&self.bundle_manifest)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path).map_err(|err| {
            Error::prepare(
                ErrorKind::Io,
                format!("Failed to read PayloadBinding {}: {err}", path.display()),
            )
            .caused_by(err)
        })?;
        let mut binding: Self = serde_json::from_str(&content).map_err(|err| {
            Error::prepare(
                ErrorKind::InvalidInput,
                format!("Invalid PayloadBinding {}: {err}", path.display()),
            )
            .caused_by(err)
        })?;
        if let Some(base) = path.parent()
            && !base.as_os_str().is_empty()
        {
            if binding.bundle_manifest.is_relative() {
                binding.bundle_manifest = base.join(&binding.bundle_manifest);
            }
            if let DeliverySpec::Preload {
                ready_file: Some(ref mut rf),
                ..
            } = binding.deliver
                && rf.is_relative()
            {
                *rf = base.join(&*rf);
            }
        }
        binding.validate()?;
        Ok(binding)
    }
}

/// Stop at the first failed binding. A single binding can itself report
/// partial progress, including when no complete binding preceded it.
pub fn execute_bindings(
    backend: &dyn WebBackend,
    bindings: &[PayloadBinding],
    stop: &AtomicBool,
) -> Result<Vec<Value>> {
    let mut results = Vec::with_capacity(bindings.len());
    for binding in bindings {
        let result = execute_binding(backend, binding, stop)
            .map_err(|err| with_completed(err, "bindings", results.len(), bindings.len()))?;
        results.push(result);
    }
    Ok(results)
}

fn with_completed(err: Error, unit: &str, completed: usize, total: usize) -> Error {
    let progress = if completed > 0 {
        Certainty::Executed
    } else {
        Certainty::NotExecuted
    };
    err.with_progress(progress)
        .with_context(format_args!("completed_{unit}={completed}/{total}"))
}

pub fn execute_binding(
    backend: &dyn WebBackend,
    binding: &PayloadBinding,
    stop: &AtomicBool,
) -> Result<Value> {
    binding.validate()?;
    let matched =
        select_targets_wait(backend, &binding.selector, binding.wait_ms, binding.poll_ms)?;
    match &binding.deliver {
        DeliverySpec::Apply => {
            let program = injectra_web::apply(&Bundle::load(&binding.bundle_manifest)?)?;
            let mut executions = Vec::with_capacity(matched.len());
            for target in &matched {
                let outcome = execute(backend, &target.reference, &program).map_err(|err| {
                    with_completed(err, "targets", executions.len(), matched.len())
                })?;
                executions.push(json!({
                    "target": target.reference.key(),
                    "title": target.title,
                    "url": target.url,
                    "result": outcome,
                }));
            }
            Ok(json!({
                "binding_id": binding.binding_id,
                "mode": "apply",
                "matched_count": executions.len(),
                "executions": executions,
            }))
        }
        DeliverySpec::Preload {
            skip_initial_apply,
            remove_on_exit,
            duration_ms,
            ready_file,
        } => {
            if matched.len() != 1 {
                return Err(Error::new(
                    ErrorKind::AmbiguousTarget,
                    Phase::Discover,
                    Certainty::NotExecuted,
                    format!(
                        "Preload delivery requires ExactOne target, but {} matched for binding {}",
                        matched.len(),
                        binding.binding_id
                    ),
                ));
            }
            let target = &matched[0];
            let execution = preload_watch(
                backend,
                &target.reference,
                &binding.bundle_manifest,
                &PreloadOptions {
                    apply_now: !*skip_initial_apply,
                    remove_on_exit: *remove_on_exit,
                    duration_ms: *duration_ms,
                    ready_file: ready_file.clone(),
                },
                stop,
            )?;
            Ok(json!({
                "binding_id": binding.binding_id,
                "mode": "preload",
                "matched_count": 1,
                "execution": execution,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use injectra_core::BackendId;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn loads_relative_manifest_and_rejects_transient_target_id() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("injectra-binding-test-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        let manifest_path = dir.join("bundle.json");
        fs::write(dir.join("style.css"), "body { color: red; }").unwrap();
        fs::write(
            &manifest_path,
            serde_json::to_vec(&json!({
                "version": 1,
                "id": "demo.plugin",
                "css": "style.css"
            }))
            .unwrap(),
        )
        .unwrap();

        let binding_path = dir.join("binding.json");
        fs::write(
            &binding_path,
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "binding_id": "main-theme",
                "bundle_manifest": "bundle.json",
                "selector": { "url_glob": "*index.html" },
                "deliver": { "mode": "apply" }
            }))
            .unwrap(),
        )
        .unwrap();

        let loaded = PayloadBinding::load(&binding_path).unwrap();
        assert_eq!(loaded.bundle_manifest, dir.join("bundle.json"));
        let bundle = loaded.preflight_bundle().unwrap();
        assert_eq!(bundle.id, "demo.plugin");

        let with_transient = json!({
            "schema_version": 1,
            "binding_id": "bad",
            "bundle_manifest": "bundle.json",
            "target_id": "T1",
            "selector": { "url_glob": "*" },
            "deliver": { "mode": "apply" }
        });
        fs::write(&binding_path, serde_json::to_vec(&with_transient).unwrap()).unwrap();
        assert_eq!(
            PayloadBinding::load(&binding_path).unwrap_err().kind,
            ErrorKind::InvalidInput
        );

        let preload_all = json!({
            "schema_version": 1,
            "binding_id": "bad-preload",
            "bundle_manifest": "bundle.json",
            "selector": { "url_glob": "*", "cardinality": "all-matching" },
            "deliver": { "mode": "preload" }
        });
        fs::write(&binding_path, serde_json::to_vec(&preload_all).unwrap()).unwrap();
        let preload_err = PayloadBinding::load(&binding_path).unwrap_err();
        assert_eq!(preload_err.kind, ErrorKind::InvalidInput);

        let missing_err = PayloadBinding::load(&dir.join("does-not-exist.json")).unwrap_err();
        assert_eq!(missing_err.kind, ErrorKind::Io);
        assert!(std::error::Error::source(&missing_err).is_some());

        let _ = BackendId::fresh();
        let _ = fs::remove_dir_all(&dir);
    }
}
