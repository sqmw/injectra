//! Stateless PayloadBinding v1 loading and multi-binding execution over a single WebBackend.
use crate::{
    PreloadOptions, eval, execute, list, page_state, preload_watch, remove, select_targets_wait,
};
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use injectra_web::{Bundle, MatchCardinality, PageContext, TargetSelector, WebBackend, WebTarget};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

pub const PAYLOAD_BINDING_SCHEMA_VERSION: u32 = 1;
const EVAL_FILE_LIMIT: u64 = 1024 * 1024;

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
    Remove {
        bundle_id: String,
    },
    List,
    Eval {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expression: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<PathBuf>,
    },
    State,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadBinding {
    pub schema_version: u32,
    pub binding_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_manifest: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<TargetSelector>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind_as: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_alias: Option<String>,
    #[serde(default = "default_binding_wait_ms")]
    pub wait_ms: u64,
    #[serde(default = "default_binding_poll_ms")]
    pub poll_ms: u64,
    pub deliver: DeliverySpec,
}

fn read_eval_file(path: &Path) -> Result<String> {
    let mut text = String::new();
    fs::File::open(path)
        .map_err(|err| {
            Error::prepare(
                ErrorKind::Io,
                format!("Failed to read evaluation file {}: {err}", path.display()),
            )
            .caused_by(err)
        })?
        .take(EVAL_FILE_LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|err| {
            Error::prepare(
                ErrorKind::Io,
                format!("Failed to read evaluation file {}: {err}", path.display()),
            )
            .caused_by(err)
        })?;
    if text.len() as u64 > EVAL_FILE_LIMIT {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            format!("Evaluation file {} exceeds 1 MiB", path.display()),
        ));
    }
    if let Some(stripped) = text.strip_prefix('\u{feff}') {
        return Ok(stripped.to_owned());
    }
    Ok(text)
}

fn resolve_eval_source(expression: Option<&str>, file: Option<&Path>) -> Result<String> {
    match (expression, file) {
        (Some(expr), None) => {
            injectra_web::evaluate_expression(expr)?;
            Ok(expr.to_owned())
        }
        (None, Some(path)) => {
            let source = read_eval_file(path)?;
            injectra_web::evaluate_expression(&source)?;
            Ok(source)
        }
        _ => Err(Error::prepare(
            ErrorKind::InvalidInput,
            "DeliverySpec::Eval requires exactly one of expression or file",
        )),
    }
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
        match (&self.selector, &self.target_alias) {
            (Some(selector), None) => {
                selector.validate()?;
            }
            (None, Some(alias)) => {
                if alias.trim().is_empty() {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        "PayloadBinding.target_alias must not be empty",
                    ));
                }
            }
            (Some(_), Some(_)) => {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    format!(
                        "PayloadBinding '{}' must specify either selector or target_alias, not both",
                        self.binding_id
                    ),
                ));
            }
            (None, None) => {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    format!(
                        "PayloadBinding '{}' requires either selector or target_alias",
                        self.binding_id
                    ),
                ));
            }
        }
        if let Some(ref alias) = self.bind_as {
            if alias.trim().is_empty() {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "PayloadBinding.bind_as must not be empty",
                ));
            }
            if let Some(ref selector) = self.selector
                && selector.cardinality != MatchCardinality::ExactOne
            {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    format!(
                        "PayloadBinding '{}' with bind_as requires ExactOne cardinality",
                        self.binding_id
                    ),
                ));
            }
        }

        match &self.deliver {
            DeliverySpec::Apply => {
                let Some(ref manifest) = self.bundle_manifest else {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        format!(
                            "PayloadBinding '{}' (mode=apply) requires bundle_manifest",
                            self.binding_id
                        ),
                    ));
                };
                if manifest.as_os_str().is_empty() {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        "PayloadBinding.bundle_manifest must not be empty",
                    ));
                }
            }
            DeliverySpec::Preload { .. } => {
                let Some(ref manifest) = self.bundle_manifest else {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        format!(
                            "PayloadBinding '{}' (mode=preload) requires bundle_manifest",
                            self.binding_id
                        ),
                    ));
                };
                if manifest.as_os_str().is_empty() {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        "PayloadBinding.bundle_manifest must not be empty",
                    ));
                }
                if let Some(ref selector) = self.selector
                    && selector.cardinality == MatchCardinality::AllMatching
                {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        format!(
                            "Preload delivery requires ExactOne cardinality for binding {}",
                            self.binding_id
                        ),
                    ));
                }
            }
            DeliverySpec::Remove { bundle_id } => {
                if self.bundle_manifest.is_some() {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        format!(
                            "PayloadBinding '{}' (mode=remove) must not specify bundle_manifest",
                            self.binding_id
                        ),
                    ));
                }
                injectra_web::validate_id(bundle_id)?;
            }
            DeliverySpec::List | DeliverySpec::State => {
                if self.bundle_manifest.is_some() {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        format!(
                            "PayloadBinding '{}' must not specify bundle_manifest for read-only delivery",
                            self.binding_id
                        ),
                    ));
                }
            }
            DeliverySpec::Eval { expression, file } => {
                if self.bundle_manifest.is_some() {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        format!(
                            "PayloadBinding '{}' (mode=eval) must not specify bundle_manifest",
                            self.binding_id
                        ),
                    ));
                }
                match (expression, file) {
                    (Some(expr), None) => {
                        injectra_web::evaluate_expression(expr)?;
                    }
                    (None, Some(path)) => {
                        if path.as_os_str().is_empty() {
                            return Err(Error::prepare(
                                ErrorKind::InvalidInput,
                                "DeliverySpec::Eval.file must not be empty",
                            ));
                        }
                    }
                    _ => {
                        return Err(Error::prepare(
                            ErrorKind::InvalidInput,
                            format!(
                                "PayloadBinding '{}' (mode=eval) requires exactly one of expression or file",
                                self.binding_id
                            ),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn preflight(&self) -> Result<()> {
        self.validate()?;
        match &self.deliver {
            DeliverySpec::Apply | DeliverySpec::Preload { .. } => {
                let manifest = self
                    .bundle_manifest
                    .as_deref()
                    .expect("validated bundle_manifest");
                Bundle::load(manifest)?;
            }
            DeliverySpec::Eval { expression, file } => {
                resolve_eval_source(expression.as_deref(), file.as_deref())?;
            }
            DeliverySpec::Remove { .. } | DeliverySpec::List | DeliverySpec::State => {}
        }
        Ok(())
    }

    pub fn preflight_bundle(&self) -> Result<Option<Bundle>> {
        self.validate()?;
        match &self.deliver {
            DeliverySpec::Apply | DeliverySpec::Preload { .. } => {
                let manifest = self
                    .bundle_manifest
                    .as_deref()
                    .expect("validated bundle_manifest");
                Ok(Some(Bundle::load(manifest)?))
            }
            _ => Ok(None),
        }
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
            if let Some(ref mut manifest) = binding.bundle_manifest
                && manifest.is_relative()
            {
                *manifest = base.join(&*manifest);
            }
            if let DeliverySpec::Preload {
                ready_file: Some(ref mut rf),
                ..
            } = binding.deliver
                && rf.is_relative()
            {
                *rf = base.join(&*rf);
            }
            if let DeliverySpec::Eval {
                file: Some(ref mut eval_file),
                ..
            } = binding.deliver
                && eval_file.is_relative()
            {
                *eval_file = base.join(&*eval_file);
            }
        }
        binding.validate()?;
        Ok(binding)
    }
}

/// Validate an ordered sequence of bindings before acquiring or launching a host session.
pub fn preflight_bindings(bindings: &[PayloadBinding]) -> Result<()> {
    let mut defined_aliases = HashSet::new();
    for (idx, binding) in bindings.iter().enumerate() {
        binding.preflight()?;
        if let Some(ref alias) = binding.target_alias
            && !defined_aliases.contains(alias.as_str())
        {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                format!(
                    "PayloadBinding '{}' references undefined target_alias '{alias}' (must be bound by an earlier step via bind_as)",
                    binding.binding_id
                ),
            ));
        }
        if let Some(ref alias) = binding.bind_as
            && !defined_aliases.insert(alias.as_str())
        {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                format!(
                    "PayloadBinding '{}' duplicates bind_as alias '{alias}'",
                    binding.binding_id
                ),
            ));
        }
        if idx + 1 < bindings.len()
            && matches!(
                binding.deliver,
                DeliverySpec::Preload { duration_ms: 0, .. }
            )
        {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                format!(
                    "PayloadBinding '{}' uses unbounded preload (duration_ms: 0) before subsequent bindings",
                    binding.binding_id
                ),
            ));
        }
    }
    Ok(())
}

#[derive(Clone)]
struct BoundTarget {
    target: WebTarget,
    requires_frames: bool,
}

fn verify_bound_target(
    backend: &dyn WebBackend,
    alias: &str,
    bound: &BoundTarget,
) -> Result<WebTarget> {
    let live = if bound.requires_frames {
        backend.targets_with_frames()?
    } else {
        backend.targets()?
    };
    if let Some(found) = live.into_iter().find(|candidate| {
        candidate.reference.key() == bound.target.reference.key()
            && candidate.context == bound.target.context
            && candidate.url == bound.target.url
    }) {
        return Ok(found);
    }
    Err(Error::new(
        ErrorKind::TargetNotFound,
        Phase::Discover,
        Certainty::NotExecuted,
        format!(
            "Bound target_alias '{alias}' (key={}, context={:?}, url={:?}) is no longer present or drifted",
            bound.target.reference.key(),
            bound.target.context,
            bound.target.url
        ),
    ))
}

/// Stop at the first failed binding. A single binding can itself report
/// partial progress, including when no complete binding preceded it.
pub fn execute_bindings(
    backend: &dyn WebBackend,
    bindings: &[PayloadBinding],
    stop: &AtomicBool,
) -> Result<Vec<Value>> {
    let initially_stopped = stop.load(Ordering::Acquire);
    let mut bound_targets: HashMap<String, BoundTarget> = HashMap::new();
    let mut results = Vec::with_capacity(bindings.len());
    for binding in bindings {
        if !initially_stopped && stop.load(Ordering::Acquire) {
            break;
        }
        let result = execute_binding_with_aliases(backend, binding, stop, &mut bound_targets)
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
    let mut bound_targets = HashMap::new();
    execute_binding_with_aliases(backend, binding, stop, &mut bound_targets)
}

fn attach_alias_fields(mut value: Value, binding: &PayloadBinding) -> Value {
    if let Some(obj) = value.as_object_mut() {
        if let Some(ref alias) = binding.bind_as {
            obj.insert("bound_alias".into(), json!(alias));
        }
        if let Some(ref alias) = binding.target_alias {
            obj.insert("target_alias".into(), json!(alias));
        }
    }
    value
}

fn run_per_target(
    matched: &[WebTarget],
    mut op: impl FnMut(&WebTarget) -> Result<Value>,
) -> Result<Vec<Value>> {
    let mut executions = Vec::with_capacity(matched.len());
    for target in matched {
        let outcome = op(target)
            .map_err(|err| with_completed(err, "targets", executions.len(), matched.len()))?;
        executions.push(json!({
            "target": target.reference.key(),
            "title": target.title,
            "url": target.url,
            "result": outcome,
        }));
    }
    Ok(executions)
}

fn execute_binding_with_aliases(
    backend: &dyn WebBackend,
    binding: &PayloadBinding,
    stop: &AtomicBool,
    bound_targets: &mut HashMap<String, BoundTarget>,
) -> Result<Value> {
    binding.validate()?;
    let (matched, requires_frames) = if let Some(ref selector) = binding.selector {
        let found = select_targets_wait(backend, selector, binding.wait_ms, binding.poll_ms)?;
        let need_frames = selector.requires_frames()
            || found
                .iter()
                .any(|t| !matches!(t.context, PageContext::MainFrame));
        (found, need_frames)
    } else if let Some(ref alias) = binding.target_alias {
        let bound = bound_targets.get(alias).ok_or_else(|| {
            Error::prepare(
                ErrorKind::InvalidInput,
                format!(
                    "PayloadBinding '{}' references undefined target_alias '{alias}'",
                    binding.binding_id
                ),
            )
        })?;
        let verified = verify_bound_target(backend, alias, bound)?;
        (vec![verified], bound.requires_frames)
    } else {
        unreachable!("PayloadBinding::validate guarantees selector or target_alias");
    };

    if let Some(ref alias) = binding.bind_as {
        if matched.len() != 1 {
            return Err(Error::new(
                ErrorKind::AmbiguousTarget,
                Phase::Discover,
                Certainty::NotExecuted,
                format!(
                    "bind_as '{alias}' requires ExactOne target, but {} matched for binding {}",
                    matched.len(),
                    binding.binding_id
                ),
            ));
        }
        bound_targets.insert(
            alias.clone(),
            BoundTarget {
                target: matched[0].clone(),
                requires_frames,
            },
        );
    }

    let report = match &binding.deliver {
        DeliverySpec::Apply => {
            let manifest = binding
                .bundle_manifest
                .as_deref()
                .expect("validated bundle_manifest");
            let program = injectra_web::apply(&Bundle::load(manifest)?)?;
            let executions = run_per_target(&matched, |target| {
                execute(backend, &target.reference, &program)
            })?;
            json!({
                "binding_id": binding.binding_id,
                "mode": "apply",
                "matched_count": executions.len(),
                "executions": executions,
            })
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
            let manifest = binding
                .bundle_manifest
                .as_deref()
                .expect("validated bundle_manifest");
            let target = &matched[0];
            let execution = preload_watch(
                backend,
                &target.reference,
                manifest,
                &PreloadOptions {
                    apply_now: !*skip_initial_apply,
                    remove_on_exit: *remove_on_exit,
                    duration_ms: *duration_ms,
                    ready_file: ready_file.clone(),
                },
                stop,
            )?;
            json!({
                "binding_id": binding.binding_id,
                "mode": "preload",
                "matched_count": 1,
                "execution": execution,
            })
        }
        DeliverySpec::Remove { bundle_id } => {
            let executions = run_per_target(&matched, |target| {
                remove(backend, &target.reference, bundle_id)
            })?;
            json!({
                "binding_id": binding.binding_id,
                "mode": "remove",
                "bundle_id": bundle_id,
                "matched_count": executions.len(),
                "executions": executions,
            })
        }
        DeliverySpec::List => {
            let executions = run_per_target(&matched, |target| list(backend, &target.reference))?;
            json!({
                "binding_id": binding.binding_id,
                "mode": "list",
                "matched_count": executions.len(),
                "executions": executions,
            })
        }
        DeliverySpec::Eval { expression, file } => {
            let source = resolve_eval_source(expression.as_deref(), file.as_deref())?;
            let executions =
                run_per_target(&matched, |target| eval(backend, &target.reference, &source))?;
            json!({
                "binding_id": binding.binding_id,
                "mode": "eval",
                "matched_count": executions.len(),
                "executions": executions,
            })
        }
        DeliverySpec::State => {
            let executions =
                run_per_target(&matched, |target| page_state(backend, &target.reference))?;
            json!({
                "binding_id": binding.binding_id,
                "mode": "state",
                "matched_count": executions.len(),
                "executions": executions,
            })
        }
    };
    Ok(attach_alias_fields(report, binding))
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
        assert_eq!(loaded.bundle_manifest, Some(dir.join("bundle.json")));
        let bundle = loaded.preflight_bundle().unwrap().unwrap();
        assert_eq!(bundle.id, "demo.plugin");

        // Manifest-less remove/list/state/eval bindings load and validate cleanly.
        let eval_js = dir.join("probe.js");
        fs::write(&eval_js, "document.title").unwrap();
        let eval_binding_path = dir.join("eval-binding.json");
        fs::write(
            &eval_binding_path,
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "binding_id": "probe",
                "target_alias": "main",
                "deliver": { "mode": "eval", "file": "probe.js" }
            }))
            .unwrap(),
        )
        .unwrap();
        let loaded_eval = PayloadBinding::load(&eval_binding_path).unwrap();
        assert!(loaded_eval.bundle_manifest.is_none());
        assert_eq!(
            loaded_eval.deliver,
            DeliverySpec::Eval {
                expression: None,
                file: Some(dir.join("probe.js")),
            }
        );
        loaded_eval.preflight().unwrap();

        let remove_binding_path = dir.join("remove-binding.json");
        fs::write(
            &remove_binding_path,
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "binding_id": "cleanup",
                "target_alias": "main",
                "deliver": { "mode": "remove", "bundle_id": "demo.plugin" }
            }))
            .unwrap(),
        )
        .unwrap();
        let loaded_remove = PayloadBinding::load(&remove_binding_path).unwrap();
        loaded_remove.preflight().unwrap();

        // Undefined alias rejected by preflight_bindings before any launch.
        let alias_err = preflight_bindings(std::slice::from_ref(&loaded_remove)).unwrap_err();
        assert_eq!(alias_err.kind, ErrorKind::InvalidInput);
        assert!(alias_err.to_string().contains("undefined target_alias"));

        // Bound alias followed by eval + remove passes preflight_bindings.
        let mut bound_apply = loaded.clone();
        bound_apply.bind_as = Some("main".into());
        preflight_bindings(&[bound_apply, loaded_eval, loaded_remove]).unwrap();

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

        // Remove with manifest or invalid bundle_id rejected.
        let bad_remove = json!({
            "schema_version": 1,
            "binding_id": "bad-remove",
            "bundle_manifest": "bundle.json",
            "selector": { "url_glob": "*" },
            "deliver": { "mode": "remove", "bundle_id": "demo.plugin" }
        });
        fs::write(&binding_path, serde_json::to_vec(&bad_remove).unwrap()).unwrap();
        assert_eq!(
            PayloadBinding::load(&binding_path).unwrap_err().kind,
            ErrorKind::InvalidInput
        );

        let bad_remove_id = json!({
            "schema_version": 1,
            "binding_id": "bad-remove-id",
            "selector": { "url_glob": "*" },
            "deliver": { "mode": "remove", "bundle_id": "bad/id" }
        });
        fs::write(&binding_path, serde_json::to_vec(&bad_remove_id).unwrap()).unwrap();
        assert_eq!(
            PayloadBinding::load(&binding_path).unwrap_err().kind,
            ErrorKind::InvalidInput
        );

        // Both selector and target_alias rejected.
        let both_sel_alias = json!({
            "schema_version": 1,
            "binding_id": "both",
            "selector": { "url_glob": "*" },
            "target_alias": "main",
            "deliver": { "mode": "list" }
        });
        fs::write(&binding_path, serde_json::to_vec(&both_sel_alias).unwrap()).unwrap();
        assert_eq!(
            PayloadBinding::load(&binding_path).unwrap_err().kind,
            ErrorKind::InvalidInput
        );

        let missing_err = PayloadBinding::load(&dir.join("does-not-exist.json")).unwrap_err();
        assert_eq!(missing_err.kind, ErrorKind::Io);
        assert!(std::error::Error::source(&missing_err).is_some());

        let _ = BackendId::fresh();
        let _ = fs::remove_dir_all(&dir);
    }
}
