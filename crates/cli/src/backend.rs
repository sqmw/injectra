use crate::args::{Backend, Endpoint};
use injectra_core::Result;
use injectra_web::WebBackend;
pub(crate) fn create(endpoint: Endpoint) -> Result<Box<dyn WebBackend>> {
    match endpoint.backend.unwrap_or(Backend::Cdp) {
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
    }
}
