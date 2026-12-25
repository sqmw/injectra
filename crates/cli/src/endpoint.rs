use crate::args::{Backend, DevEndpoint, Endpoint};
use injectra_core::{Error, ErrorKind, Result};
use injectra_hosts::{discover_running, discover_running_for_executable};
use std::{
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResolvedEndpoint {
    Port(u16),
    Session(PathBuf),
    Pid(u32),
    Artifact(PathBuf),
}

pub(crate) fn resolve_dev_endpoint(endpoint: DevEndpoint) -> Result<(Backend, ResolvedEndpoint)> {
    let backend = match endpoint.backend {
        Some(backend) => Some(backend),
        None if endpoint.artifact.is_some() => Some(Backend::Bootstrap),
        None => None,
    };
    resolve_endpoint(Endpoint {
        backend,
        port: endpoint.port,
        session: endpoint.session,
        pid: endpoint.pid,
        app: endpoint.app,
        artifact: endpoint.artifact,
    })
}

pub(crate) fn resolve_endpoint(endpoint: Endpoint) -> Result<(Backend, ResolvedEndpoint)> {
    let backend = endpoint.backend.unwrap_or(Backend::Cdp);
    if !matches!(backend, Backend::Webview2) && (endpoint.pid.is_some() || endpoint.app.is_some()) {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "--pid and --app are only supported with --backend webview2",
        ));
    }
    if !matches!(backend, Backend::Bootstrap) && endpoint.artifact.is_some() {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "--artifact is only supported with --backend bootstrap",
        ));
    }
    let resolved = match backend {
        Backend::Cdp => ResolvedEndpoint::Port(endpoint.port.ok_or("--port is required for CDP")?),
        Backend::GeckoBidi => {
            ResolvedEndpoint::Port(endpoint.port.ok_or("--port is required for gecko-bidi")?)
        }
        Backend::Webkit => {
            ResolvedEndpoint::Session(endpoint.session.ok_or("--session is required for WebKit")?)
        }
        Backend::ElectronGadget => {
            ResolvedEndpoint::Session(endpoint.session.ok_or("--session is required for Gadget")?)
        }
        Backend::Webview2 => {
            injectra_frida::ensure_windows_x64_supported()?;
            let pid = if let Some(pid) = endpoint.pid {
                pid
            } else if let Some(app) = endpoint.app.as_deref() {
                resolve_webview2_pid(app, None, 0)?.0
            } else {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--pid or --app is required for WebView2",
                ));
            };
            ResolvedEndpoint::Pid(pid)
        }
        Backend::Bootstrap => ResolvedEndpoint::Artifact(
            endpoint
                .artifact
                .ok_or("--artifact is required for Bootstrap")?,
        ),
    };
    Ok((backend, resolved))
}

/// Resolve a single running main WebView2 host PID for `app`, optionally waiting up to `wait_ms`.
/// Fails closed with [`ErrorKind::AmbiguousTarget`] when multiple main instances match.
pub(crate) fn resolve_webview2_pid(
    app: &Path,
    executable: Option<&Path>,
    wait_ms: u64,
) -> Result<(u32, PathBuf)> {
    let deadline = Instant::now() + Duration::from_millis(wait_ms);
    loop {
        let (main_candidates, aux) = if let Some(exe) = executable {
            let (candidates, _ports, aux) = discover_running_for_executable(app, exe)?;
            (candidates, aux)
        } else {
            let report = discover_running(Some(app), None)?;
            (report.main_candidates, report.auxiliary_count)
        };
        if main_candidates.len() > 1 {
            let candidates: Vec<String> = main_candidates
                .iter()
                .map(|c| format!("pid={} ({})", c.pid, c.executable.display()))
                .collect();
            return Err(Error::prepare(
                ErrorKind::AmbiguousTarget,
                format!(
                    "Multiple running main instances matched {} for webview2; rerun with --pid from candidates: [{}]",
                    app.display(),
                    candidates.join(", ")
                ),
            ));
        }
        if let Some(candidate) = main_candidates.first() {
            return Ok((candidate.pid, candidate.executable.clone()));
        }
        let now = Instant::now();
        if now >= deadline {
            let suffix = if wait_ms > 0 {
                format!(" within {wait_ms}ms for webview2")
            } else {
                "; pass a running --pid or launch the app first".to_owned()
            };
            return Err(Error::prepare(
                ErrorKind::TargetNotFound,
                format!(
                    "No running main process found for {}{suffix} (auxiliary child count: {aux})",
                    app.display()
                ),
            ));
        }
        thread::sleep((deadline - now).min(Duration::from_millis(200)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_endpoint(backend: Option<Backend>) -> Endpoint {
        Endpoint {
            backend,
            port: None,
            session: None,
            pid: None,
            app: None,
            artifact: None,
        }
    }

    #[test]
    fn rejects_pid_or_app_for_non_webview2_backends() {
        let mut ep = empty_endpoint(Some(Backend::Cdp));
        ep.port = Some(9222);
        ep.pid = Some(123);
        let err = resolve_endpoint(ep).unwrap_err();
        assert_eq!(err.kind, ErrorKind::InvalidInput);
        assert!(err.to_string().contains("--backend webview2"));
    }

    #[test]
    fn resolves_explicit_port_and_session_endpoints() {
        let mut cdp = empty_endpoint(None);
        cdp.port = Some(9222);
        assert_eq!(
            resolve_endpoint(cdp).unwrap().1,
            ResolvedEndpoint::Port(9222)
        );

        let mut wk = empty_endpoint(Some(Backend::Webkit));
        wk.session = Some(PathBuf::from("s.json"));
        assert_eq!(
            resolve_endpoint(wk).unwrap().1,
            ResolvedEndpoint::Session(PathBuf::from("s.json"))
        );
    }

    #[test]
    fn rejects_missing_required_fields_per_backend() {
        assert_eq!(
            resolve_endpoint(empty_endpoint(Some(Backend::Cdp)))
                .unwrap_err()
                .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            resolve_endpoint(empty_endpoint(Some(Backend::GeckoBidi)))
                .unwrap_err()
                .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            resolve_endpoint(empty_endpoint(Some(Backend::Webkit)))
                .unwrap_err()
                .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            resolve_endpoint(empty_endpoint(Some(Backend::ElectronGadget)))
                .unwrap_err()
                .kind,
            ErrorKind::InvalidInput
        );
    }

    #[test]
    fn resolve_dev_endpoint_defaults_artifact_to_bootstrap_and_port_to_cdp() {
        let art = DevEndpoint {
            backend: None,
            port: None,
            session: None,
            pid: None,
            app: None,
            artifact: Some(PathBuf::from("artifact.json")),
        };
        assert_eq!(
            resolve_dev_endpoint(art).unwrap(),
            (
                Backend::Bootstrap,
                ResolvedEndpoint::Artifact(PathBuf::from("artifact.json"))
            )
        );
        let cdp = DevEndpoint {
            backend: None,
            port: Some(9222),
            session: None,
            pid: None,
            app: None,
            artifact: None,
        };
        assert_eq!(
            resolve_dev_endpoint(cdp).unwrap(),
            (Backend::Cdp, ResolvedEndpoint::Port(9222))
        );
        let bad = DevEndpoint {
            backend: Some(Backend::Cdp),
            port: None,
            session: None,
            pid: None,
            app: None,
            artifact: Some(PathBuf::from("artifact.json")),
        };
        assert_eq!(
            resolve_dev_endpoint(bad).unwrap_err().kind,
            ErrorKind::InvalidInput
        );
    }
}
