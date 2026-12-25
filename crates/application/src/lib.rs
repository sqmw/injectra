//! Reusable Web injection use cases; concrete backends are supplied by the caller.
use injectra_core::{
    Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef, require_capability,
};
use injectra_web::{
    Bundle, ContextFilter, PAGE_EVALUATE, POLICY_ERROR_PREFIX, TargetSelector, WEB_TARGETS_FRAMES,
    WEB_TARGETS_GUEST_VIEW, WebBackend, WebSession, WebTarget,
};
use serde_json::Value;
use std::{
    ops::ControlFlow,
    path::Path,
    thread,
    time::{Duration, Instant},
};

fn classify_policy_error(error: Error) -> Error {
    let message = error.to_string();
    if error.kind == ErrorKind::Execution && message.contains(POLICY_ERROR_PREFIX) {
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

fn poll_until<T, E>(
    wait_ms: u64,
    poll_ms: u64,
    mut step: impl FnMut() -> ControlFlow<Result<T>, E>,
    on_timeout: impl FnOnce(E) -> Error,
) -> Result<T> {
    let deadline = (wait_ms > 0).then(|| Instant::now() + Duration::from_millis(wait_ms));
    let interval = Duration::from_millis(poll_ms.clamp(50, 2000));
    loop {
        let retry_state = match step() {
            ControlFlow::Break(done) => return done,
            ControlFlow::Continue(state) => state,
        };
        let Some(limit) = deadline else {
            return Err(on_timeout(retry_state));
        };
        let now = Instant::now();
        if now >= limit {
            return Err(on_timeout(retry_state));
        }
        thread::sleep((limit - now).min(interval));
    }
}

pub(crate) fn connect_checked(
    backend: &dyn WebBackend,
    target: &TargetRef,
    required: &[Capability],
) -> Result<Box<dyn WebSession>> {
    target.ensure_backend(backend.id())?;
    let session = backend.connect(target)?;
    if session.target() != target {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "backend connected a different target",
        ));
    }
    for cap in required {
        require_capability(session.capabilities(), *cap)?;
    }
    Ok(session)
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
    poll_until(
        wait_ms,
        poll_ms,
        || match query() {
            Ok(list) if !list.is_empty() => ControlFlow::Break(Ok(list)),
            Ok(_) => ControlFlow::Continue(None),
            Err(err)
                if err.kind == ErrorKind::Connection && err.certainty == Certainty::NotExecuted =>
            {
                ControlFlow::Continue(Some(err.to_string()))
            }
            Err(err) => ControlFlow::Break(Err(err)),
        },
        |last_error| {
            let detail = last_error
                .map(|msg| format!(" ({msg})"))
                .unwrap_or_default();
            Error::new(
                ErrorKind::Timeout,
                Phase::Discover,
                Certainty::NotExecuted,
                format!("Timed out after {wait_ms}ms waiting for debuggable target{detail}"),
            )
        },
    )
}

fn check_selector_capabilities(backend: &dyn WebBackend, selector: &TargetSelector) -> Result<()> {
    let caps = backend.discovery_capabilities();
    let has_frames = caps.contains(&WEB_TARGETS_FRAMES);
    let has_guest = caps.contains(&WEB_TARGETS_GUEST_VIEW);
    if (selector.context == ContextFilter::SubFrame || selector.frame_name.is_some()) && !has_frames
    {
        return Err(Error::new(
            ErrorKind::Unsupported,
            Phase::Discover,
            Certainty::NotExecuted,
            "Selected backend does not support SubFrame target discovery (missing web.targets.frames)",
        ));
    }
    if (selector.context == ContextFilter::GuestView || selector.guest_type.is_some()) && !has_guest
    {
        return Err(Error::new(
            ErrorKind::Unsupported,
            Phase::Discover,
            Certainty::NotExecuted,
            "Selected backend does not support GuestView target discovery (missing web.targets.guest-view)",
        ));
    }
    if selector.parent_url_glob.is_some() && !has_frames && !has_guest {
        return Err(Error::new(
            ErrorKind::Unsupported,
            Phase::Discover,
            Certainty::NotExecuted,
            "Selected backend does not support nested frame or guest target discovery for parent_url_glob",
        ));
    }
    Ok(())
}

pub fn select_targets_wait(
    backend: &dyn WebBackend,
    selector: &TargetSelector,
    wait_ms: u64,
    poll_ms: u64,
) -> Result<Vec<WebTarget>> {
    selector.validate()?;
    check_selector_capabilities(backend, selector)?;
    let caps = backend.discovery_capabilities();
    let include_frames = selector.requires_frames()
        && (caps.contains(&WEB_TARGETS_FRAMES) || caps.contains(&WEB_TARGETS_GUEST_VIEW));
    let query = || {
        if include_frames {
            backend.targets_with_frames()
        } else {
            backend.targets()
        }
    };
    poll_until(
        wait_ms,
        poll_ms,
        || match query() {
            Ok(mut list) => {
                if selector.requires_title() && !list.is_empty() {
                    let indices: Vec<usize> = list
                        .iter()
                        .enumerate()
                        .filter(|(_, target)| selector.matches_non_title_in(target, &list))
                        .map(|(idx, _)| idx)
                        .collect();
                    if !indices.is_empty() {
                        let mut subset: Vec<WebTarget> =
                            indices.iter().map(|&idx| list[idx].clone()).collect();
                        if let Err(err) = backend.resolve_target_titles(&mut subset) {
                            if err.kind == ErrorKind::Connection
                                && err.certainty == Certainty::NotExecuted
                            {
                                return ControlFlow::Continue(err);
                            }
                            return ControlFlow::Break(Err(err));
                        }
                        for (idx, resolved) in indices.into_iter().zip(subset) {
                            list[idx].title = resolved.title;
                        }
                    }
                }
                match selector.select(&list) {
                    Ok(matched) => ControlFlow::Break(Ok(matched.into_iter().cloned().collect())),
                    Err(err) if err.kind == ErrorKind::TargetNotFound => ControlFlow::Continue(err),
                    Err(err) => ControlFlow::Break(Err(err)),
                }
            }
            Err(err)
                if err.kind == ErrorKind::Connection && err.certainty == Certainty::NotExecuted =>
            {
                ControlFlow::Continue(err)
            }
            Err(err) => ControlFlow::Break(Err(err)),
        },
        |retry_error| {
            if wait_ms > 0 {
                retry_error.with_context(format_args!("waited_ms={wait_ms}"))
            } else {
                retry_error
            }
        },
    )
}

mod preload;
pub use preload::{PreloadOptions, preload_watch};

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
pub fn page_state(backend: &dyn WebBackend, target: &TargetRef) -> Result<Value> {
    execute(backend, target, &injectra_web::page_state())
}
pub fn eval(backend: &dyn WebBackend, target: &TargetRef, expression: &str) -> Result<Value> {
    execute(
        backend,
        target,
        &injectra_web::evaluate_expression(expression)?,
    )
}
pub fn execute(backend: &dyn WebBackend, target: &TargetRef, program: &str) -> Result<Value> {
    let mut session = connect_checked(backend, target, &[PAGE_EVALUATE])?;
    session
        .evaluate_page(program)
        .map_err(classify_policy_error)
}

pub mod dev;
pub mod recipe;
pub use recipe::{
    DeliverySpec, PAYLOAD_BINDING_SCHEMA_VERSION, PayloadBinding, execute_binding,
    execute_bindings, preflight_bindings,
};
