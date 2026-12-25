use crate::{args::Endpoint, backend, output};
use injectra_core::{Result, TargetRef};
use serde_json::{Value, json};
use std::{fs, io::Read, path::PathBuf};

const EVAL_LIMIT: u64 = 1024 * 1024;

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
    url_glob: Option<String>,
    title_contains: Option<String>,
    title_glob: Option<String>,
) -> Result<Value> {
    let backend = backend::create(endpoint)?;
    let targets = if url_glob.is_some() || title_contains.is_some() || title_glob.is_some() {
        let selector = injectra_web::TargetSelector {
            url_glob,
            title_contains,
            title_glob,
            context: if include_frames {
                injectra_web::ContextFilter::Any
            } else {
                injectra_web::ContextFilter::MainFrame
            },
            cardinality: injectra_web::MatchCardinality::AllMatching,
            ..Default::default()
        };
        injectra_application::select_targets_wait(backend.as_ref(), &selector, wait_ms, 200)?
    } else {
        injectra_application::targets_wait(backend.as_ref(), include_frames, wait_ms, 200)?
    };
    if include_frames {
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
    let backend = backend::create(endpoint)?;
    output::with_ctrl_c_flag(|stop| {
        injectra_application::preload_watch(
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
        )
    })
}

pub(crate) fn apply(endpoint: Endpoint, target: String, bundle: PathBuf) -> Result<Value> {
    let backend = backend::create(endpoint)?;
    injectra_application::apply(
        backend.as_ref(),
        &TargetRef::new(backend.id(), target),
        &bundle,
    )
}

pub(crate) fn remove(endpoint: Endpoint, target: String, id: String) -> Result<Value> {
    let backend = backend::create(endpoint)?;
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
) -> Result<Value> {
    let source = read_eval_source(expression, file)?;
    let backend = backend::create(endpoint)?;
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
