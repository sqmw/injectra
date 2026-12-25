//! Authenticated target-side Bootstrap bridge. No application-brand or UI assumptions.
mod auth;
mod broker;
mod host;
mod model;
mod routes;
pub use auth::{proof, random_token};
pub use broker::Broker;
pub use host::BootstrapHost;
pub use model::*;
pub use routes::router;

use injectra_core::{BackendId, Capability, Error, ErrorKind, Result, TargetRef};
use injectra_web::{
    PAGE_EVALUATE, PageContext, WEB_TARGETS_FRAMES, WEB_TARGETS_GUEST_VIEW, WebBackend, WebSession,
    WebTarget,
};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
const CAPABILITIES: &[Capability] = &[PAGE_EVALUATE];
const DISCOVERY_CAPS: &[Capability] = &[WEB_TARGETS_FRAMES, WEB_TARGETS_GUEST_VIEW];
pub const EVALUATION_SOURCE: &str = include_str!("../helper/evaluation.cjs");
pub const BOOTSTRAP_SOURCE: &str = include_str!("../helper/bootstrap.cjs");

/// Match a stack frame emitted by `evaluation.cjs` (`injectra://request/<id>?revision=<hash>&...`).
pub fn is_request_frame_for_revision(frame: &str, revision_hash: &str) -> bool {
    frame.contains("injectra://request/") && frame.contains(&format!("?revision={revision_hash}&"))
}

pub struct BootstrapBackend {
    id: BackendId,
    broker: Arc<Broker>,
    timeout: Duration,
    submission: Option<(String, String)>,
}
impl BootstrapBackend {
    pub fn new(broker: Arc<Broker>) -> Self {
        Self {
            id: BackendId::fresh(),
            broker,
            timeout: Duration::from_secs(15),
            submission: None,
        }
    }
    /// Attach request provenance without changing the backend/target identity.
    pub fn for_submission(&self, request: &str, revision: &str) -> Self {
        Self {
            id: self.id.clone(),
            broker: self.broker.clone(),
            timeout: self.timeout,
            submission: Some((request.into(), revision.into())),
        }
    }
    pub fn evaluate_revision(
        &self,
        target: &TargetRef,
        revision: &str,
        source: &str,
    ) -> Result<Value> {
        target.ensure_backend(&self.id)?;
        self.broker
            .submit(target.key(), revision, source, self.timeout)
    }
}
impl BootstrapBackend {
    fn map_target(&self, t: &TargetStatus, all: &[TargetStatus]) -> WebTarget {
        let context = match t.context_kind {
            Some(ContextKind::SubFrame) => {
                let raw_parent = t.parent_page.as_deref().unwrap_or("");
                let resolved_parent = all
                    .iter()
                    .find(|p| p.pid == t.pid && p.instance == t.instance && p.page == raw_parent)
                    .map(|p| p.id.clone())
                    .unwrap_or_else(|| raw_parent.to_owned());
                PageContext::SubFrame {
                    parent_id: resolved_parent,
                    frame_id: t.frame_id.clone().unwrap_or_else(|| t.page.clone()),
                    depth: t.depth.unwrap_or(1),
                    name: t.name.clone(),
                }
            }
            Some(ContextKind::GuestView) => {
                let resolved_parent = t.parent_page.as_deref().map(|raw| {
                    all.iter()
                        .find(|p| p.pid == t.pid && p.instance == t.instance && p.page == raw)
                        .map(|p| p.id.clone())
                        .unwrap_or_else(|| raw.to_owned())
                });
                PageContext::GuestView {
                    parent_id: resolved_parent,
                    guest_type: t.guest_type.clone().unwrap_or_else(|| "webview".to_owned()),
                }
            }
            None | Some(ContextKind::MainFrame) => PageContext::MainFrame,
        };
        WebTarget {
            reference: TargetRef::new(&self.id, t.id.clone()),
            title: t.title.clone(),
            url: t.url.clone(),
            context,
        }
    }
}
impl WebBackend for BootstrapBackend {
    fn id(&self) -> &BackendId {
        &self.id
    }
    fn discovery_capabilities(&self) -> &[Capability] {
        DISCOVERY_CAPS
    }
    fn targets(&self) -> Result<Vec<WebTarget>> {
        let all = self.broker.targets();
        Ok(all
            .iter()
            .filter(|t| matches!(t.context_kind, None | Some(ContextKind::MainFrame)))
            .map(|t| self.map_target(t, &all))
            .collect())
    }
    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        let all = self.broker.targets();
        Ok(all.iter().map(|t| self.map_target(t, &all)).collect())
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        target.ensure_backend(&self.id)?;
        if !self
            .targets_with_frames()?
            .iter()
            .any(|t| &t.reference == target)
        {
            return Err(Error::prepare(
                ErrorKind::TargetNotFound,
                "Bootstrap target is stale or disconnected",
            ));
        }
        Ok(Box::new(Session {
            target: target.clone(),
            broker: self.broker.clone(),
            timeout: self.timeout,
            submission: self.submission.clone(),
        }))
    }
}
struct Session {
    target: TargetRef,
    broker: Arc<Broker>,
    timeout: Duration,
    submission: Option<(String, String)>,
}
impl WebSession for Session {
    fn target(&self) -> &TargetRef {
        &self.target
    }
    fn capabilities(&self) -> &[Capability] {
        CAPABILITIES
    }
    fn evaluate_page(&mut self, source: &str) -> Result<Value> {
        match &self.submission {
            Some((request, revision)) => self.broker.submit_with_request_id(
                self.target.key(),
                revision,
                source,
                request,
                self.timeout,
            ),
            None => self
                .broker
                .submit(self.target.key(), "adhoc", source, self.timeout),
        }
    }
}
