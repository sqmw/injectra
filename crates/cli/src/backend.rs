use crate::args::{Backend, Endpoint};
use injectra_core::{Error, ErrorKind, Result};
use injectra_web::WebBackend;

pub(crate) fn create(endpoint: Endpoint) -> Result<Box<dyn WebBackend>> {
    let backend = endpoint.backend.unwrap_or(Backend::Cdp);
    if !matches!(backend, Backend::Webview2) && (endpoint.pid.is_some() || endpoint.app.is_some()) {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "--pid and --app are only supported with --backend webview2",
        ));
    }
    match backend {
        Backend::Cdp => Ok(Box::new(injectra_cdp::CdpBackend::new(
            endpoint.port.ok_or("--port is required for CDP")?,
        )?)),
        Backend::GeckoBidi => Ok(Box::new(injectra_gecko_bidi::GeckoBidiBackend::new(
            endpoint.port.ok_or("--port is required for gecko-bidi")?,
        )?)),
        Backend::Webkit => Ok(Box::new(injectra_webkit::WebkitBackend::new(
            &endpoint.session.ok_or("--session is required for WebKit")?,
        )?)),
        Backend::ElectronGadget => Ok(Box::new(
            injectra_electron_gadget::ElectronGadgetBackend::new(
                &endpoint.session.ok_or("--session is required for Gadget")?,
            )?,
        )),
        Backend::Webview2 => {
            injectra_frida::ensure_windows_x64_supported()?;
            let pid = if let Some(pid) = endpoint.pid {
                pid
            } else if let Some(app) = endpoint.app.as_deref() {
                let report = injectra_hosts::discover_running(Some(app), None)?;
                if report.main_candidates.is_empty() {
                    return Err(Error::prepare(
                        ErrorKind::TargetNotFound,
                        format!(
                            "No running main process found for {}; pass a running --pid or launch the app first (auxiliary child count: {})",
                            app.display(),
                            report.auxiliary_count
                        ),
                    ));
                }
                if report.main_candidates.len() > 1 {
                    let candidates: Vec<String> = report
                        .main_candidates
                        .iter()
                        .map(|c| format!("pid={} ({})", c.pid, c.executable.display()))
                        .collect();
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        format!(
                            "Multiple running main instances matched; rerun with --pid from candidates: [{}]",
                            candidates.join(", ")
                        ),
                    ));
                }
                report.main_candidates[0].pid
            } else {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--pid or --app is required for WebView2",
                ));
            };
            Ok(Box::new(injectra_webview2::Webview2Backend::new(pid)?))
        }
    }
}
