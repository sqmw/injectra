//! WKWebView page adapter through the native main-thread execution API.
use injectra_core::{BackendId, Certainty, Result, TargetRef};
use injectra_frida::Bridge;
use injectra_web::{PageRpc, RpcWebBackend, WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(25);

#[derive(Clone)]
struct WebkitRpc {
    bridge: Bridge,
}

impl PageRpc for WebkitRpc {
    fn route_label(&self) -> &'static str {
        "WKWebView"
    }

    fn validates_target_on_eval(&self) -> bool {
        true
    }

    fn fetch_targets(&self, _include_frames: bool) -> Result<Value> {
        self.bridge
            .request_with("targets", json!({}), TIMEOUT, Certainty::NotExecuted)
    }

    fn evaluate_page(&self, target_key: &str, source: &str) -> Result<Value> {
        self.bridge.request_with(
            "evaluate",
            json!({ "target": target_key, "source": source }),
            TIMEOUT,
            Certainty::Unknown,
        )
    }
}

pub struct WebkitBackend {
    inner: RpcWebBackend<WebkitRpc>,
}

impl WebkitBackend {
    pub fn new(session: &Path) -> Result<Self> {
        let bridge = Bridge::new(
            session,
            vec![
                ("route.py", include_str!("../helper/route.py")),
                ("agent.js", include_str!("../helper/agent.js")),
                ("webkit_agent.js", include_str!("../helper/webkit_agent.js")),
                ("macos_appkit.js", include_str!("../helper/macos_appkit.js")),
            ],
        )?;
        Ok(Self {
            inner: RpcWebBackend::new(WebkitRpc { bridge }),
        })
    }
}

impl WebBackend for WebkitBackend {
    fn id(&self) -> &BackendId {
        self.inner.id()
    }
    fn targets(&self) -> Result<Vec<WebTarget>> {
        self.inner.targets()
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        self.inner.connect(target)
    }
}
