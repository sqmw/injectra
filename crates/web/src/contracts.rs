use injectra_core::{BackendId, Capability, Error, ErrorKind, Result, TargetRef};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

pub const PAGE_EVALUATE: Capability = Capability("web.page.evaluate");
pub const PAGE_PRELOAD: Capability = Capability("web.page.preload");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreloadRegistration {
    pub script_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum LifecycleEvent {
    Navigated {
        target_id: String,
        url: String,
    },
    ChildAttached {
        session_id: String,
        target_id: String,
        url: String,
        preload_installed: bool,
    },
    TargetDestroyed {
        target_id: String,
    },
}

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

    /// Register a document-initialization script executed automatically on future navigations.
    fn add_preload_script(&mut self, _source: &str) -> Result<PreloadRegistration> {
        Err(Error::prepare(
            ErrorKind::Unsupported,
            "session backend does not support document-start preload scripts",
        ))
    }

    /// Unregister a previously installed document-initialization script.
    fn remove_preload_script(&mut self, _script_id: &str) -> Result<()> {
        Err(Error::prepare(
            ErrorKind::Unsupported,
            "session backend does not support document-start preload scripts",
        ))
    }

    /// Drain pending navigation or child-target lifecycle events up to `timeout`.
    fn poll_lifecycle(&mut self, _timeout: Duration) -> Result<Vec<LifecycleEvent>> {
        Err(Error::prepare(
            ErrorKind::Unsupported,
            "session backend does not support lifecycle event polling",
        ))
    }
}

pub trait WebBackend {
    fn id(&self) -> &BackendId;
    fn targets(&self) -> Result<Vec<WebTarget>>;
    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        self.targets()
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>>;
}
