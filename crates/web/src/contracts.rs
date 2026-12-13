use injectra_core::{BackendId, Capability, Result, TargetRef};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PAGE_EVALUATE: Capability = Capability("web.page.evaluate");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum PageContext {
    MainFrame,
    SubFrame {
        parent_id: String,
        frame_id: String,
        depth: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    GuestView {
        #[serde(skip_serializing_if = "Option::is_none")]
        parent_id: Option<String>,
        guest_type: String,
    },
}

#[derive(Debug, Clone)]
pub struct WebTarget {
    pub reference: TargetRef,
    pub title: String,
    pub url: String,
    pub context: PageContext,
}

/// Connected page context; not a generic JavaScript or native agent environment.
/// Evaluation awaits promises and returns JSON by value. Dropping is not rollback.
pub trait WebSession {
    fn target(&self) -> &TargetRef;
    fn capabilities(&self) -> &[Capability];
    fn evaluate_page(&mut self, source: &str) -> Result<Value>;
}

pub trait WebBackend {
    fn id(&self) -> &BackendId;
    fn targets(&self) -> Result<Vec<WebTarget>>;
    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        self.targets()
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>>;
}
