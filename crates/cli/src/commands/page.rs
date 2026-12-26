use crate::{
    args::{Backend, ContextFilterArg, Endpoint},
    backend,
    bootstrap_session::BootstrapAccess,
    output,
};
use injectra_core::{Error, ErrorKind, Result, TargetRef};
use serde_json::{Value, json};
use std::{fs, io::Read, path::PathBuf};

const EVAL_LIMIT: u64 = 1024 * 1024;

pub(crate) struct TargetFilterArgs {
    pub(crate) url_exact: Option<String>,
    pub(crate) url_prefix: Option<String>,
    pub(crate) url_glob: Option<String>,
    pub(crate) url_exclude_globs: Vec<String>,
    pub(crate) title_exact: Option<String>,
    pub(crate) title_contains: Option<String>,
    pub(crate) title_glob: Option<String>,
    pub(crate) context: Option<ContextFilterArg>,
    pub(crate) ignore_case: bool,
}

impl TargetFilterArgs {
    fn has_filters(&self) -> bool {
        self.url_exact.is_some()
            || self.url_prefix.is_some()
            || self.url_glob.is_some()
            || !self.url_exclude_globs.is_empty()
            || self.title_exact.is_some()
            || self.title_contains.is_some()
            || self.title_glob.is_some()
            || self.context.is_some()
    }
}

pub(crate) fn read_eval_source(
    expression: Option<String>,
    file: Option<PathBuf>,
) -> Result<String> {
    if let Some(expr) = expression {
        return Ok(expr);
    }
    let path = file.ok_or("either --expression or --file is required")?;
    let mut text = String::new();
    fs::File::open(path)?
        .take(EVAL_LIMIT + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > EVAL_LIMIT {
        return Err("evaluation file exceeds 1 MiB".into());
    }
    Ok(text)
}

pub(crate) fn targets(
    endpoint: Endpoint,
    include_frames: bool,
    wait_ms: u64,
    filters: TargetFilterArgs,
) -> Result<Value> {
    let backend = backend::create_with_access(endpoint, BootstrapAccess::ReadOnly, wait_ms)?;
    let (targets, emit_context) = if filters.has_filters() {
        let context = filters
            .context
            .map(Into::into)
            .unwrap_or(if include_frames {
                injectra_web::ContextFilter::Any
            } else {
                injectra_web::ContextFilter::MainFrame
            });
        let selector = injectra_web::TargetSelector {
            url_exact: filters.url_exact,
            url_prefix: filters.url_prefix,
            url_glob: filters.url_glob,
            url_exclude_globs: filters.url_exclude_globs,
            title_exact: filters.title_exact,
            title_contains: filters.title_contains,
            title_glob: filters.title_glob,
            ignore_case: filters.ignore_case,
            context,
            cardinality: injectra_web::MatchCardinality::AllMatching,
            ..Default::default()
        };
        let emit_ctx = include_frames || selector.requires_frames();
        let found =
            injectra_application::select_targets_wait(backend.as_ref(), &selector, wait_ms, 200)?;
        (found, emit_ctx)
    } else {
        let found =
            injectra_application::targets_wait(backend.as_ref(), include_frames, wait_ms, 200)?;
        (found, include_frames)
    };
    if emit_context {
        Ok(Value::Array(
            targets
                .into_iter()
                .map(|t| {
                    json!({
                        "id": t.reference.key(),
                        "title": t.title,
                        "url": t.url,
                        "context": t.context,
                    })
                })
                .collect(),
        ))
    } else {
        // Preserve the v0.1 CLI wire format, without serializing internal identity.
        Ok(Value::Array(
            targets
                .into_iter()
                .map(|t| json!({"id":t.reference.key(),"title":t.title,"url":t.url}))
                .collect(),
        ))
    }
}

pub(crate) fn preload(
    endpoint: Endpoint,
    target: String,
    bundle: PathBuf,
    skip_initial_apply: bool,
    remove_on_exit: bool,
    duration_ms: u64,
    ready_file: Option<PathBuf>,
) -> Result<Value> {
    if matches!(endpoint.backend, Some(Backend::Bootstrap)) {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Bootstrap backend does not support document-start preload (dom-ready runs after initial document parsing)",
        ));
    }
    output::with_shutdown_flag(|stop| {
        let backend = backend::create(endpoint)?;
        let res = injectra_application::preload_watch(
            backend.as_ref(),
            &TargetRef::new(backend.id(), target),
            &bundle,
            &injectra_application::PreloadOptions {
                apply_now: !skip_initial_apply,
                remove_on_exit,
                duration_ms,
                ready_file,
            },
            stop,
        );
        drop(backend);
        res
    })
}

pub(crate) fn apply(
    endpoint: Endpoint,
    target: String,
    bundle: PathBuf,
    acknowledge_unknown: Option<String>,
) -> Result<Value> {
    let backend = backend::create_with_access(
        endpoint,
        BootstrapAccess::Mutating {
            acknowledge_unknown,
        },
        0,
    )?;
    injectra_application::apply(
        backend.as_ref(),
        &TargetRef::new(backend.id(), target),
        &bundle,
    )
}

pub(crate) fn remove(
    endpoint: Endpoint,
    target: String,
    id: String,
    acknowledge_unknown: Option<String>,
) -> Result<Value> {
    let backend = backend::create_with_access(
        endpoint,
        BootstrapAccess::Mutating {
            acknowledge_unknown,
        },
        0,
    )?;
    injectra_application::remove(backend.as_ref(), &TargetRef::new(backend.id(), target), &id)
}

pub(crate) fn list(endpoint: Endpoint, target: String) -> Result<Value> {
    let backend = backend::create(endpoint)?;
    injectra_application::list(backend.as_ref(), &TargetRef::new(backend.id(), target))
}

pub(crate) fn eval(
    endpoint: Endpoint,
    target: String,
    expression: Option<String>,
    file: Option<PathBuf>,
    acknowledge_unknown: Option<String>,
) -> Result<Value> {
    let source = read_eval_source(expression, file)?;
    let backend = backend::create_with_access(
        endpoint,
        BootstrapAccess::Mutating {
            acknowledge_unknown,
        },
        0,
    )?;
    injectra_application::eval(
        backend.as_ref(),
        &TargetRef::new(backend.id(), target),
        &source,
    )
}

pub(crate) fn prepare(app: PathBuf, output: PathBuf, data_mode: String) -> Result<Value> {
    let data_mode = if data_mode == "shared" {
        injectra_preparation::DataMode::Shared
    } else {
        injectra_preparation::DataMode::Isolated
    };
    Ok(serde_json::to_value(injectra_preparation::prepare(
        &injectra_preparation::PrepareRequest {
            source_app: app,
            output_root: output,
            data_mode,
        },
    )?)
    .expect("artifact serializes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_eval_source_rejects_oversized_files() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("injectra-eval-test-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        let ok_file = dir.join("ok.js");
        fs::write(&ok_file, "document.title").unwrap();
        assert_eq!(
            read_eval_source(None, Some(ok_file)).unwrap(),
            "document.title"
        );

        let big_file = dir.join("big.js");
        fs::write(&big_file, vec![b'a'; (EVAL_LIMIT as usize) + 1]).unwrap();
        assert!(read_eval_source(None, Some(big_file)).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
