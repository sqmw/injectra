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
    /// Returns true when `evaluate_page` atomically re-validates exact target identity
    /// inside the remote helper and fails with `TargetNotFound / NotExecuted` before executing.
    /// Allows `RpcWebBackend::connect` to skip a redundant `fetch_targets` round-trip.
    fn validates_target_on_eval(&self) -> bool {
        false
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
        if !self.rpc.validates_target_on_eval() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[derive(Clone)]
    struct StubRpc {
        validates_on_eval: bool,
        fetch_calls: Arc<AtomicUsize>,
        eval_calls: Arc<AtomicUsize>,
    }

    impl PageRpc for StubRpc {
        fn route_label(&self) -> &'static str {
            "Stub"
        }
        fn validates_target_on_eval(&self) -> bool {
            self.validates_on_eval
        }
        fn fetch_targets(&self, _include_frames: bool) -> Result<Value> {
            self.fetch_calls.fetch_add(1, Ordering::Relaxed);
            Ok(json!([{"id": "p1", "title": "P1", "url": "https://example.test/"}]))
        }
        fn evaluate_page(&self, target_key: &str, _source: &str) -> Result<Value> {
            self.eval_calls.fetch_add(1, Ordering::Relaxed);
            if target_key != "p1" {
                return Err(Error::new(
                    ErrorKind::TargetNotFound,
                    Phase::Connect,
                    Certainty::NotExecuted,
                    "stale target",
                ));
            }
            Ok(json!("ok"))
        }
    }

    #[test]
    fn connect_skips_redundant_fetch_targets_only_when_eval_validates_target() {
        // Default validates_on_eval=false still probes fetch_targets in connect().
        let fetch_default = Arc::new(AtomicUsize::new(0));
        let eval_default = Arc::new(AtomicUsize::new(0));
        let b_default = RpcWebBackend::new(StubRpc {
            validates_on_eval: false,
            fetch_calls: Arc::clone(&fetch_default),
            eval_calls: Arc::clone(&eval_default),
        });
        let missing = TargetRef::new(b_default.id(), "missing");
        assert_eq!(
            b_default.connect(&missing).err().unwrap().kind,
            ErrorKind::TargetNotFound
        );
        assert_eq!(fetch_default.load(Ordering::Relaxed), 1);

        // Opt-in validates_on_eval=true skips connect() fetch_targets while keeping foreign-backend rejection and eval validation.
        let fetch_opt = Arc::new(AtomicUsize::new(0));
        let eval_opt = Arc::new(AtomicUsize::new(0));
        let b_opt = RpcWebBackend::new(StubRpc {
            validates_on_eval: true,
            fetch_calls: Arc::clone(&fetch_opt),
            eval_calls: Arc::clone(&eval_opt),
        });
        let foreign = TargetRef::new(&BackendId::fresh(), "p1");
        assert_eq!(
            b_opt.connect(&foreign).err().unwrap().kind,
            ErrorKind::InvalidInput
        );
        let mut sess = b_opt.connect(&TargetRef::new(b_opt.id(), "p1")).unwrap();
        assert_eq!(fetch_opt.load(Ordering::Relaxed), 0);
        assert_eq!(sess.evaluate_page("1").unwrap(), json!("ok"));
        assert_eq!(eval_opt.load(Ordering::Relaxed), 1);

        let mut stale_sess = b_opt
            .connect(&TargetRef::new(b_opt.id(), "missing"))
            .unwrap();
        let err = stale_sess.evaluate_page("1").unwrap_err();
        assert_eq!(
            (err.kind, err.phase, err.certainty),
            (
                ErrorKind::TargetNotFound,
                Phase::Connect,
                Certainty::NotExecuted
            )
        );
    }
}
