//! Electron page backend through the target's original Node environment.
use injectra_core::{BackendId, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_frida::Bridge;
use injectra_web::{PAGE_EVALUATE, PageContext, WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};
pub struct ElectronGadgetBackend {
    id: BackendId,
    bridge: Bridge,
}
impl ElectronGadgetBackend {
    pub fn new(session: &Path) -> Result<Self> {
        Ok(Self {
            id: BackendId::fresh(),
            bridge: Bridge::new(
                session,
                vec![
                    ("route.py", include_str!("../helper/route.py")),
                    ("agent.js", include_str!("../helper/agent.js")),
                ],
            )?,
        })
    }
}
impl WebBackend for ElectronGadgetBackend {
    fn id(&self) -> &BackendId {
        &self.id
    }
    fn targets(&self) -> Result<Vec<WebTarget>> {
        self.fetch_targets(false)
    }
    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        self.fetch_targets(true)
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        target.ensure_backend(&self.id)?;
        if !self
            .targets_with_frames()?
            .iter()
            .any(|page| &page.reference == target)
        {
            return Err(Error::prepare(
                ErrorKind::TargetNotFound,
                "target must match exactly one current Gadget page; run targets again",
            ));
        }
        Ok(Box::new(PageSession {
            target: target.clone(),
            bridge: self.bridge.clone(),
        }))
    }
}
impl ElectronGadgetBackend {
    fn fetch_targets(&self, include_frames: bool) -> Result<Vec<WebTarget>> {
        let decode_err = |msg: &str| {
            Error::new(
                ErrorKind::Protocol,
                Phase::Decode,
                Certainty::NotExecuted,
                msg,
            )
        };
        let value = self.bridge.request_with(
            "targets",
            json!({ "include_frames": include_frames }),
            Duration::from_secs(25),
            Certainty::NotExecuted,
        )?;
        value
            .as_array()
            .ok_or_else(|| decode_err("Invalid page list"))?
            .iter()
            .map(|v| {
                let context = v
                    .get("context")
                    .and_then(|c| serde_json::from_value::<PageContext>(c.clone()).ok())
                    .unwrap_or(PageContext::MainFrame);
                Ok(WebTarget {
                    reference: TargetRef::new(
                        &self.id,
                        v["id"]
                            .as_str()
                            .ok_or_else(|| decode_err("Missing page id"))?,
                    ),
                    title: v["title"]
                        .as_str()
                        .ok_or_else(|| decode_err("Missing page title"))?
                        .into(),
                    url: v["url"]
                        .as_str()
                        .ok_or_else(|| decode_err("Missing page URL"))?
                        .into(),
                    context,
                })
            })
            .collect()
    }
}
struct PageSession {
    target: TargetRef,
    bridge: Bridge,
}
impl WebSession for PageSession {
    fn target(&self) -> &TargetRef {
        &self.target
    }
    fn capabilities(&self) -> &[injectra_core::Capability] {
        &[PAGE_EVALUATE]
    }
    fn evaluate_page(&mut self, source: &str) -> Result<Value> {
        self.bridge.request(
            "evaluate",
            json!({"target":self.target.key(),"source":source}),
        )
    }
}
