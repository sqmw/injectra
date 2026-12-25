use super::CdpSession;
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use serde_json::{Value, json};
use std::time::Duration;

impl CdpSession {
    pub(crate) fn frame_tree(&mut self) -> Result<Value> {
        self.call_collecting(
            "Page.getFrameTree",
            json!({}),
            Phase::Discover,
            Certainty::NotExecuted,
        )
        .map(|(v, _)| v)
    }

    pub(crate) fn validate_frame_present(&mut self, frame_id: &str) -> Result<()> {
        let tree = self.call_collecting(
            "Page.getFrameTree",
            json!({}),
            Phase::Connect,
            Certainty::NotExecuted,
        )?;
        if let Some(root) = tree.0.get("frameTree")
            && frame_tree_contains(root, frame_id)
        {
            return Ok(());
        }
        Err(Error::prepare(
            ErrorKind::TargetNotFound,
            "subframe target not found in frame tree; run targets --include-frames again",
        ))
    }

    pub(super) fn resolve_frame_main_world_context(&mut self, frame_id: &str) -> Result<u64> {
        self.validate_frame_present(frame_id)?;
        let _ = self.call_collecting(
            "DOM.getDocument",
            json!({"depth": 0}),
            Phase::Connect,
            Certainty::NotExecuted,
        );
        let (_, events) = self.call_collecting(
            "Runtime.enable",
            json!({}),
            Phase::Connect,
            Certainty::NotExecuted,
        )?;
        for event in &events {
            if let Some(id) = match_default_frame_context(event, frame_id) {
                return Ok(id);
            }
        }
        if let Some(id) = self.rpc.wait_for_event(
            Duration::from_millis(250),
            Duration::from_millis(50),
            |msg| match_default_frame_context(msg, frame_id),
        ) {
            return Ok(id);
        }
        Err(Error::prepare(
            ErrorKind::TargetNotFound,
            "subframe main-world execution context unavailable",
        ))
    }
}

fn frame_tree_contains(node: &Value, frame_id: &str) -> bool {
    if node["frame"]["id"].as_str() == Some(frame_id) {
        return true;
    }
    node["childFrames"]
        .as_array()
        .is_some_and(|children| children.iter().any(|c| frame_tree_contains(c, frame_id)))
}

fn match_default_frame_context(event: &Value, frame_id: &str) -> Option<u64> {
    if event["method"].as_str() != Some("Runtime.executionContextCreated") {
        return None;
    }
    let ctx = &event["params"]["context"];
    let aux = &ctx["auxData"];
    if aux["frameId"].as_str() == Some(frame_id) && aux["isDefault"].as_bool() == Some(true) {
        ctx["id"].as_u64()
    } else {
        None
    }
}
