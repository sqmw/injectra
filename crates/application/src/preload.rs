//! A confirmed registration is an executed target operation even if the
//! initial evaluation, local ready marker or observer subsequently fails.
use crate::{classify_policy_error, connect_checked};
use injectra_core::{Certainty, Error, ErrorKind, Result, TargetRef};
use injectra_web::{Bundle, LifecycleEvent, PAGE_EVALUATE, PAGE_PRELOAD, WebBackend};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

#[derive(Debug, Clone)]
pub struct PreloadOptions {
    pub apply_now: bool,
    pub remove_on_exit: bool,
    pub duration_ms: u64,
    pub ready_file: Option<PathBuf>,
}

pub fn preload_watch(
    backend: &dyn WebBackend,
    target: &TargetRef,
    manifest: &Path,
    opts: &PreloadOptions,
    stop: &AtomicBool,
) -> Result<Value> {
    target.ensure_backend(backend.id())?;
    let parsed = Bundle::load(manifest)?;
    let apply_program = injectra_web::apply(&parsed)?;
    let preload_program = injectra_web::preload_apply(&parsed)?;

    let mut session = connect_checked(backend, target, &[PAGE_EVALUATE, PAGE_PRELOAD])?;
    let preload = session.as_preload().ok_or_else(|| {
        Error::prepare(
            ErrorKind::Unsupported,
            "session backend does not support document-start preload scripts",
        )
    })?;

    let initially_stopped = stop.load(Ordering::Acquire);
    let registration = preload.add_preload_script(&preload_program)?;

    let watched = (|| -> Result<_> {
        if !initially_stopped && stop.load(Ordering::Acquire) {
            return Ok((None, 0, 0));
        }
        let initial_apply = opts
            .apply_now
            .then(|| {
                preload
                    .evaluate_page(&apply_program)
                    .map_err(classify_policy_error)
            })
            .transpose()?;
        if let Some(ref ready_path) = opts.ready_file {
            if let Some(parent) = ready_path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            let tmp_path = ready_path.with_extension("tmp");
            let payload = serde_json::to_vec(&json!({
                "bundle_id": parsed.id,
                "script_id": registration.script_id,
                "target": target.key(),
            }))
            .expect("ready marker serializes");
            fs::write(&tmp_path, payload)?;
            fs::rename(&tmp_path, ready_path)?;
        }

        let deadline = (opts.duration_ms > 0)
            .then(|| Instant::now() + Duration::from_millis(opts.duration_ms));
        let mut navigations = 0usize;
        let mut auto_attached = 0usize;
        while !stop.load(Ordering::Acquire) {
            let step = if let Some(limit) = deadline {
                let Some(remaining) = limit.checked_duration_since(Instant::now()) else {
                    break;
                };
                remaining.min(Duration::from_millis(150))
            } else {
                Duration::from_millis(150)
            };
            let events = preload.poll_lifecycle(step)?;
            for event in events {
                match event {
                    LifecycleEvent::Navigated { .. } => navigations += 1,
                    LifecycleEvent::ChildAttached { .. } => auto_attached += 1,
                    LifecycleEvent::TargetDestroyed { .. } => {}
                }
            }
        }

        Ok((initial_apply, navigations, auto_attached))
    })();

    // Remove only our own registration, including on local I/O failure.
    let unregistered = preload.remove_preload_script(&registration.script_id);
    let (initial_apply, navigations, auto_attached) = match (watched, unregistered) {
        (Ok(progress), Ok(())) => progress,
        (Err(err), Err(cleanup)) => {
            return Err(registered(err)
                .with_progress(cleanup.certainty)
                .with_context(format_args!("preload cleanup failed: {cleanup}")));
        }
        (Err(err), _) | (_, Err(err)) => return Err(registered(err)),
    };
    let removed_current = if opts.remove_on_exit {
        Some(
            preload
                .evaluate_page(&injectra_web::remove(&parsed.id).map_err(registered)?)
                .map_err(classify_policy_error)
                .map_err(registered)?,
        )
    } else {
        None
    };

    Ok(json!({
        "bundle_id": parsed.id,
        "script_id": registration.script_id,
        "target": target.key(),
        "initial_apply": initial_apply,
        "navigations": navigations,
        "auto_attached": auto_attached,
        "removed_preload": true,
        "removed_current": removed_current,
    }))
}

fn registered(err: Error) -> Error {
    err.with_progress(Certainty::Executed)
        .with_context("preload_registered=true")
}
