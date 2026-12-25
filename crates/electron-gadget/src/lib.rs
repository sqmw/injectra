//! Electron page backend through the target's original Node environment.
use injectra_core::{BackendId, Certainty, Result, TargetRef};
use injectra_frida::Bridge;
use injectra_web::{PageRpc, RpcWebBackend, WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(25);

#[derive(Clone)]
struct ElectronGadgetRpc {
    bridge: Bridge,
}

impl PageRpc for ElectronGadgetRpc {
    fn route_label(&self) -> &'static str {
        "Gadget"
    }

    fn supports_frames(&self) -> bool {
        true
    }

    fn fetch_targets(&self, include_frames: bool) -> Result<Value> {
        self.bridge.request_with(
            "targets",
            json!({ "include_frames": include_frames }),
            TIMEOUT,
            Certainty::NotExecuted,
        )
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

pub struct ElectronGadgetBackend {
    inner: RpcWebBackend<ElectronGadgetRpc>,
}

impl ElectronGadgetBackend {
    pub fn new(session: &Path) -> Result<Self> {
        let bridge = Bridge::new(
            session,
            vec![
                ("route.py", include_str!("../helper/route.py")),
                ("agent.js", include_str!("../helper/agent.js")),
                (
                    "electron_pages.js",
                    include_str!("../helper/electron_pages.js"),
                ),
            ],
        )?;
        Ok(Self {
            inner: RpcWebBackend::new(ElectronGadgetRpc { bridge }),
        })
    }
}

impl WebBackend for ElectronGadgetBackend {
    fn id(&self) -> &BackendId {
        self.inner.id()
    }
    fn targets(&self) -> Result<Vec<WebTarget>> {
        self.inner.targets()
    }
    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        self.inner.targets_with_frames()
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        self.inner.connect(target)
    }
}
