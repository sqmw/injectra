//! Reusable Bridge + Adapter scaffolding for RPC-backed Web backends (Frida/helper/bridge).
use crate::{PAGE_EVALUATE, PageContext, WebBackend, WebSession, WebTarget};
use injectra_core::{BackendId, Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use serde_json::Value;

const EVAL_CAPABILITIES: &[Capability] = &[PAGE_EVALUATE];

/// Transport-agnostic RPC port implemented by concrete helper-backed Web adapters.
pub trait PageRpc: Clone + 'static {
    fn route_label(&self) -> &'static str;
    fn supports_frames(&self) -> bool {
        false
    }
    fn discovery_capabilities(&self) -> &[Capability] {
        &[]
    }
    fn fetch_targets(&self, include_frames: bool) -> Result<Value>;
    fn evaluate_page(&self, target_key: &str, source: &str) -> Result<Value>;
}

/// Decode a standard JSON array of `{id, title, url, context?}` target descriptors.
pub fn decode_targets(
    backend_id: &BackendId,
    value: Value,
    parse_context: bool,
) -> Result<Vec<WebTarget>> {
    let decode_err = |msg: &str| {
        Error::new(
            ErrorKind::Protocol,
            Phase::Decode,
            Certainty::NotExecuted,
            msg,
        )
    };
    let items = value
        .as_array()
        .ok_or_else(|| decode_err("Invalid target list returned by helper"))?;
    items
        .iter()
        .map(|entry| {
            let id = entry["id"]
                .as_str()
                .ok_or_else(|| decode_err("Missing target id"))?;
            let title = entry["title"]
                .as_str()
                .ok_or_else(|| decode_err("Missing target title"))?;
            let url = entry["url"]
                .as_str()
                .ok_or_else(|| decode_err("Missing target url"))?;
            let context = if parse_context {
                entry
                    .get("context")
                    .and_then(|c| serde_json::from_value::<PageContext>(c.clone()).ok())
                    .unwrap_or(PageContext::MainFrame)
            } else {
                PageContext::MainFrame
            };
            Ok(WebTarget {
                reference: TargetRef::new(backend_id, id),
                title: title.into(),
                url: url.into(),
                context,
            })
        })
        .collect()
}

/// Reusable `WebBackend` implementation parameterized by a concrete `PageRpc` bridge.
pub struct RpcWebBackend<T: PageRpc> {
    id: BackendId,
    rpc: T,
}

impl<T: PageRpc> RpcWebBackend<T> {
    pub fn new(rpc: T) -> Self {
        Self {
            id: BackendId::fresh(),
            rpc,
        }
    }

    pub fn rpc(&self) -> &T {
        &self.rpc
    }
}

impl<T: PageRpc> WebBackend for RpcWebBackend<T> {
    fn id(&self) -> &BackendId {
        &self.id
    }

    fn discovery_capabilities(&self) -> &[Capability] {
        self.rpc.discovery_capabilities()
    }

    fn targets(&self) -> Result<Vec<WebTarget>> {
        let value = self.rpc.fetch_targets(false)?;
        decode_targets(&self.id, value, self.rpc.supports_frames())
    }

    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        if !self.rpc.supports_frames() {
            return self.targets();
        }
        let value = self.rpc.fetch_targets(true)?;
        decode_targets(&self.id, value, true)
    }

    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        target.ensure_backend(&self.id)?;
        let current = if self.rpc.supports_frames() {
            self.targets_with_frames()?
        } else {
            self.targets()?
        };
        if !current.iter().any(|page| &page.reference == target) {
            return Err(Error::prepare(
                ErrorKind::TargetNotFound,
                format!(
                    "target must match exactly one current {} page; run targets again",
                    self.rpc.route_label()
                ),
            ));
        }
        Ok(Box::new(RpcWebSession {
            target: target.clone(),
            rpc: self.rpc.clone(),
        }))
    }
}

struct RpcWebSession<T: PageRpc> {
    target: TargetRef,
    rpc: T,
}

impl<T: PageRpc> WebSession for RpcWebSession<T> {
    fn target(&self) -> &TargetRef {
        &self.target
    }

    fn capabilities(&self) -> &[Capability] {
        EVAL_CAPABILITIES
    }

    fn evaluate_page(&mut self, source: &str) -> Result<Value> {
        self.rpc.evaluate_page(self.target.key(), source)
    }
}
