use crate::{
    args::{Backend, Endpoint},
    bootstrap_session::{BootstrapAccess, ManagedBootstrapBackend},
    endpoint::{ResolvedEndpoint, resolve_endpoint},
};
use injectra_core::{Error, ErrorKind, Result};
use injectra_web::WebBackend;

pub(crate) fn create(endpoint: Endpoint) -> Result<Box<dyn WebBackend>> {
    create_with_access(endpoint, BootstrapAccess::ReadOnly, 0)
}

pub(crate) fn create_with_access(
    endpoint: Endpoint,
    access: BootstrapAccess,
    wait_ms: u64,
) -> Result<Box<dyn WebBackend>> {
    let (backend, resolved) = resolve_endpoint(endpoint)?;
    if matches!(
        access,
        BootstrapAccess::Mutating {
            acknowledge_unknown: Some(_)
        }
    ) && !matches!(backend, Backend::Bootstrap)
    {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "--acknowledge-unknown is only supported with --backend bootstrap",
        ));
    }
    create_resolved_with_access(backend, resolved, access, wait_ms)
}

pub(crate) fn create_resolved(
    backend: Backend,
    resolved: ResolvedEndpoint,
) -> Result<Box<dyn WebBackend>> {
    create_resolved_with_access(backend, resolved, BootstrapAccess::ReadOnly, 0)
}

pub(crate) fn create_resolved_with_access(
    backend: Backend,
    resolved: ResolvedEndpoint,
    access: BootstrapAccess,
    wait_ms: u64,
) -> Result<Box<dyn WebBackend>> {
    match backend {
        Backend::Cdp => {
            let ResolvedEndpoint::Port(port) = resolved else {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--port is required for CDP",
                ));
            };
            Ok(Box::new(injectra_cdp::CdpBackend::new(port)?))
        }
        Backend::GeckoBidi => {
            let ResolvedEndpoint::Port(port) = resolved else {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--port is required for gecko-bidi",
                ));
            };
            Ok(Box::new(injectra_gecko_bidi::GeckoBidiBackend::new(port)?))
        }
        Backend::Webkit => {
            let ResolvedEndpoint::Session(session) = resolved else {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--session is required for WebKit",
                ));
            };
            Ok(Box::new(injectra_webkit::WebkitBackend::new(&session)?))
        }
        Backend::ElectronGadget => {
            let ResolvedEndpoint::Session(session) = resolved else {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--session is required for Gadget",
                ));
            };
            Ok(Box::new(
                injectra_electron_gadget::ElectronGadgetBackend::new(&session)?,
            ))
        }
        Backend::Webview2 => {
            let ResolvedEndpoint::Pid(pid) = resolved else {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--pid or --app is required for WebView2",
                ));
            };
            Ok(Box::new(injectra_webview2::Webview2Backend::new(pid)?))
        }
        Backend::Bootstrap => {
            let ResolvedEndpoint::Artifact(artifact) = resolved else {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--artifact is required for Bootstrap",
                ));
            };
            Ok(Box::new(ManagedBootstrapBackend::open(
                &artifact, access, wait_ms,
            )?))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn factory_rejects_mismatched_endpoint_variants_and_zero_ports() {
        assert_eq!(
            create_resolved(Backend::Cdp, ResolvedEndpoint::Port(0))
                .err()
                .unwrap()
                .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            create_resolved(Backend::Cdp, ResolvedEndpoint::Pid(10))
                .err()
                .unwrap()
                .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            create_resolved(
                Backend::GeckoBidi,
                ResolvedEndpoint::Session(PathBuf::from("s"))
            )
            .err()
            .unwrap()
            .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            create_resolved(Backend::Webkit, ResolvedEndpoint::Port(9222))
                .err()
                .unwrap()
                .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            create_resolved(Backend::ElectronGadget, ResolvedEndpoint::Port(9222))
                .err()
                .unwrap()
                .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            create_resolved(Backend::Webview2, ResolvedEndpoint::Port(9222))
                .err()
                .unwrap()
                .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            create_resolved(Backend::Bootstrap, ResolvedEndpoint::Port(9222))
                .err()
                .unwrap()
                .kind,
            ErrorKind::InvalidInput
        );
    }

    #[test]
    fn factory_constructs_loopback_backends_with_valid_port() {
        assert!(create_resolved(Backend::Cdp, ResolvedEndpoint::Port(9222)).is_ok());
        assert!(create_resolved(Backend::GeckoBidi, ResolvedEndpoint::Port(9223)).is_ok());
    }
}
