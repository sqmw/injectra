//! Reusable Web injection use cases; concrete backends are supplied by the caller.
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result, TargetRef, require_capability};
use injectra_web::{
    Bundle, LifecycleEvent, PAGE_EVALUATE, PAGE_PRELOAD, TargetSelector, WebBackend, WebTarget,
};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

fn classify_policy_error(error: Error) -> Error {
    let message = error.to_string();
    if error.kind == ErrorKind::Execution && message.contains("[injectra:policy:") {
        Error::new(
            ErrorKind::PolicyBlocked,
            error.phase,
            error.certainty,
            message,
        )
        .caused_by(error)
    } else {
        error
    }
}

pub fn targets(backend: &dyn WebBackend) -> Result<Vec<WebTarget>> {
    backend.targets()
}
pub fn targets_with_frames(backend: &dyn WebBackend) -> Result<Vec<WebTarget>> {
    backend.targets_with_frames()
}

pub fn targets_wait(
    backend: &dyn WebBackend,
    include_frames: bool,
    wait_ms: u64,
    poll_ms: u64,
) -> Result<Vec<WebTarget>> {
    let query = || {
        if include_frames {
            backend.targets_with_frames()
        } else {
            backend.targets()
        }
    };
    if wait_ms == 0 {
        return query();
    }
    let deadline = Instant::now() + Duration::from_millis(wait_ms);
    let interval = Duration::from_millis(poll_ms.clamp(50, 2000));
    loop {
        let last_error: Option<String> = match query() {
            Ok(list) if !list.is_empty() => return Ok(list),
            Ok(_) => None,
            Err(err)
                if err.kind == ErrorKind::Connection && err.certainty == Certainty::NotExecuted =>
            {
                Some(err.to_string())
            }
            Err(err) => return Err(err),
        };
        let now = Instant::now();
        if now >= deadline {
            let detail = last_error
                .map(|msg| format!(" ({msg})"))
                .unwrap_or_default();
            return Err(Error::new(
                ErrorKind::Timeout,
                Phase::Discover,
                Certainty::NotExecuted,
                format!("Timed out after {wait_ms}ms waiting for debuggable target{detail}"),
            ));
        }
        thread::sleep((deadline - now).min(interval));
    }
}

pub fn select_targets_wait(
    backend: &dyn WebBackend,
    selector: &TargetSelector,
    wait_ms: u64,
    poll_ms: u64,
) -> Result<Vec<WebTarget>> {
    selector.validate()?;
    let include_frames = selector.requires_frames();
    let query = || {
        if include_frames {
            backend.targets_with_frames()
        } else {
            backend.targets()
        }
    };
    let deadline = (wait_ms > 0).then(|| Instant::now() + Duration::from_millis(wait_ms));
    let interval = Duration::from_millis(poll_ms.clamp(50, 2000));
    loop {
        let retry_error = match query() {
            Ok(list) => match selector.select(&list) {
                Ok(matched) => return Ok(matched.into_iter().cloned().collect()),
                Err(err) if err.kind == ErrorKind::TargetNotFound => err,
                Err(err) => return Err(err),
            },
            Err(err)
                if err.kind == ErrorKind::Connection && err.certainty == Certainty::NotExecuted =>
            {
                err
            }
            Err(err) => return Err(err),
        };
        let Some(limit) = deadline else {
            return Err(retry_error);
        };
        let now = Instant::now();
        if now >= limit {
            return Err(retry_error);
        }
        thread::sleep((limit - now).min(interval));
    }
}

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

    let mut session = backend.connect(target)?;
    if session.target() != target {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "backend connected a different target",
        ));
    }
    require_capability(session.capabilities(), PAGE_EVALUATE)?;
    require_capability(session.capabilities(), PAGE_PRELOAD)?;

    let registration = session.add_preload_script(&preload_program)?;
    let initial_apply = if opts.apply_now {
        match session.evaluate_page(&apply_program) {
            Ok(val) => Some(val),
            Err(err) => {
                let _ = session.remove_preload_script(&registration.script_id);
                return Err(classify_policy_error(err));
            }
        }
    } else {
        None
    };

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

    let deadline =
        (opts.duration_ms > 0).then(|| Instant::now() + Duration::from_millis(opts.duration_ms));
    let mut navigations = 0usize;
    let mut auto_attached = 0usize;
    while !stop.load(Ordering::Relaxed) {
        let step = if let Some(limit) = deadline {
            let Some(remaining) = limit.checked_duration_since(Instant::now()) else {
                break;
            };
            remaining.min(Duration::from_millis(150))
        } else {
            Duration::from_millis(150)
        };
        let events = session.poll_lifecycle(step)?;
        for event in events {
            match event {
                LifecycleEvent::Navigated { .. } => navigations += 1,
                LifecycleEvent::ChildAttached { .. } => auto_attached += 1,
                LifecycleEvent::TargetDestroyed { .. } => {}
            }
        }
    }

    session.remove_preload_script(&registration.script_id)?;
    let removed_current = if opts.remove_on_exit {
        Some(
            session
                .evaluate_page(&injectra_web::remove(&parsed.id)?)
                .map_err(classify_policy_error)?,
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

pub fn apply(backend: &dyn WebBackend, target: &TargetRef, manifest: &Path) -> Result<Value> {
    execute(
        backend,
        target,
        &injectra_web::apply(&Bundle::load(manifest)?)?,
    )
}
pub fn remove(backend: &dyn WebBackend, target: &TargetRef, id: &str) -> Result<Value> {
    execute(backend, target, &injectra_web::remove(id)?)
}
pub fn list(backend: &dyn WebBackend, target: &TargetRef) -> Result<Value> {
    execute(backend, target, &injectra_web::list())
}
pub fn eval(backend: &dyn WebBackend, target: &TargetRef, expression: &str) -> Result<Value> {
    execute(
        backend,
        target,
        &injectra_web::evaluate_expression(expression)?,
    )
}
pub fn execute(backend: &dyn WebBackend, target: &TargetRef, program: &str) -> Result<Value> {
    target.ensure_backend(backend.id())?;
    let mut session = backend.connect(target)?;
    if session.target() != target {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "backend connected a different target",
        ));
    }
    require_capability(session.capabilities(), PAGE_EVALUATE)?;
    session
        .evaluate_page(program)
        .map_err(classify_policy_error)
}

pub mod dev;
pub mod recipe;
pub use recipe::{DeliverySpec, PAYLOAD_BINDING_SCHEMA_VERSION, PayloadBinding, execute_binding};
