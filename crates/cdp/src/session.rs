use injectra_core::{Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{LifecycleEvent, PAGE_EVALUATE, PAGE_PRELOAD, PreloadRegistration, WebSession};
use injectra_ws_rpc::{RpcDialect, WsRpcClient, validate_loopback_ws_url};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(5);
const PAGE_PRELOAD_CAPS: &[Capability] = &[PAGE_EVALUATE, PAGE_PRELOAD];
const EVAL_ONLY_CAPS: &[Capability] = &[PAGE_EVALUATE];

pub(crate) fn validate_socket(address: &str, port: u16) -> Result<injectra_ws_rpc::Url> {
    let url = validate_loopback_ws_url(address, port)?;
    if !(url.path().starts_with("/devtools/page/") || url.path().starts_with("/devtools/iframe/")) {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "CDP page socket must target /devtools/page/ or /devtools/iframe/",
        ));
    }
    Ok(url)
}

struct CdpDialect;

impl RpcDialect for CdpDialect {
    fn build_request(&self, id: u64, method: &str, params: Value, session: Option<&str>) -> Value {
        let mut payload = json!({"id": id, "method": method, "params": params});
        if let Some(sid) = session {
            payload["sessionId"] = json!(sid);
        }
        payload
    }

    fn is_event(&self, message: &Value) -> bool {
        message.get("method").is_some()
    }

    fn parse_response(&self, message: &Value, phase: Phase, certainty: Certainty) -> Result<Value> {
        if let Some(error) = message.get("error") {
            return Err(Error::new(
                ErrorKind::Protocol,
                phase,
                certainty,
                format!("CDP error: {error}"),
            ));
        }
        message.get("result").cloned().ok_or_else(|| {
            Error::new(
                ErrorKind::Protocol,
                Phase::Decode,
                certainty,
                "CDP reply missing result",
            )
        })
    }

    fn timeout_message(&self, _method: &str) -> String {
        "CDP command timed out".into()
    }

    fn closed_message(&self) -> &'static str {
        "debugger connection closed"
    }
}

pub(crate) struct CdpSession {
    rpc: WsRpcClient<CdpDialect>,
    target: TargetRef,
    frame_id: Option<String>,
    page_enabled: bool,
    auto_attach_enabled: bool,
    preload_sources: Vec<(String, String)>,
    child_preloads: Vec<(String, String, String)>,
}

impl CdpSession {
    pub(crate) fn connect(address: &str, port: u16, target: TargetRef) -> Result<Self> {
        Self::connect_with_frame(address, port, target, None)
    }

    pub(crate) fn connect_with_frame(
        address: &str,
        port: u16,
        target: TargetRef,
        frame_id: Option<String>,
    ) -> Result<Self> {
        let url = validate_socket(address, port)?;
        let rpc = WsRpcClient::connect_loopback(&url, port, TIMEOUT, TIMEOUT, CdpDialect)?;
        Ok(Self {
            rpc,
            target,
            frame_id,
            page_enabled: false,
            auto_attach_enabled: false,
            preload_sources: Vec::new(),
            child_preloads: Vec::new(),
        })
    }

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

    fn resolve_frame_main_world_context(&mut self, frame_id: &str) -> Result<u64> {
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

    fn call_collecting(
        &mut self,
        method: &str,
        params: Value,
        phase: Phase,
        certainty: Certainty,
    ) -> Result<(Value, Vec<Value>)> {
        self.rpc.call(
            None, method, params, phase, certainty, certainty, TIMEOUT, true,
        )
    }

    fn call_on_session(
        &mut self,
        session_id: Option<&str>,
        method: &str,
        params: Value,
        phase: Phase,
        certainty: Certainty,
    ) -> Result<Value> {
        self.rpc
            .call(
                session_id, method, params, phase, certainty, certainty, TIMEOUT, false,
            )
            .map(|(res, _)| res)
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.call_on_session(None, method, params, Phase::Execute, Certainty::Unknown)
    }

    fn ensure_page_enabled(&mut self) -> Result<()> {
        if !self.page_enabled {
            self.call_on_session(
                None,
                "Page.enable",
                json!({}),
                Phase::Connect,
                Certainty::NotExecuted,
            )?;
            self.page_enabled = true;
        }
        Ok(())
    }

    fn attach_preloads_to_child(
        &mut self,
        child_session_id: &str,
        page_like: bool,
        waiting: bool,
    ) -> bool {
        let mut all_ok = page_like && !self.preload_sources.is_empty();
        if page_like {
            let _ = self.call_on_session(
                Some(child_session_id),
                "Page.enable",
                json!({}),
                Phase::Execute,
                Certainty::Unknown,
            );
            for (parent_script_id, src) in self.preload_sources.clone() {
                match self.call_on_session(
                    Some(child_session_id),
                    "Page.addScriptToEvaluateOnNewDocument",
                    json!({ "source": src }),
                    Phase::Execute,
                    Certainty::Unknown,
                ) {
                    Ok(res) => {
                        if let Some(cid) = res.get("identifier").and_then(Value::as_str) {
                            self.child_preloads.push((
                                parent_script_id,
                                child_session_id.to_owned(),
                                cid.to_owned(),
                            ));
                        }
                    }
                    Err(_) => {
                        all_ok = false;
                    }
                }
            }
        }
        if waiting {
            let _ = self.call_on_session(
                Some(child_session_id),
                "Runtime.runIfWaitingForDebugger",
                json!({}),
                Phase::Execute,
                Certainty::Unknown,
            );
        }
        all_ok
    }

    fn drain_lifecycle_buffer(&mut self) -> Vec<LifecycleEvent> {
        let buffered = self.rpc.drain_events();
        let mut events = Vec::new();
        for ev in buffered {
            match ev["method"].as_str().unwrap_or("") {
                "Target.attachedToTarget" => {
                    let params = &ev["params"];
                    let Some(sid) = params["sessionId"].as_str() else {
                        continue;
                    };
                    let target_id = params["targetInfo"]["targetId"]
                        .as_str()
                        .unwrap_or(sid)
                        .to_owned();
                    let target_type = params["targetInfo"]["type"].as_str().unwrap_or("page");
                    let page_like = matches!(target_type, "page" | "iframe" | "webview");
                    let url = params["targetInfo"]["url"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    let waiting = params["waitingForDebugger"].as_bool().unwrap_or(false);
                    let preload_installed = self.attach_preloads_to_child(sid, page_like, waiting);
                    events.push(LifecycleEvent::ChildAttached {
                        session_id: sid.to_owned(),
                        target_id,
                        url,
                        preload_installed,
                    });
                }
                "Page.frameNavigated" => {
                    let frame = &ev["params"]["frame"];
                    if frame.get("parentId").and_then(Value::as_str).is_none() {
                        events.push(LifecycleEvent::Navigated {
                            target_id: frame["id"].as_str().unwrap_or_default().to_owned(),
                            url: frame["url"].as_str().unwrap_or_default().to_owned(),
                        });
                    }
                }
                "Target.detachedFromTarget" => {
                    let tid = ev["params"]["targetId"]
                        .as_str()
                        .or_else(|| ev["params"]["sessionId"].as_str())
                        .unwrap_or_default();
                    if !tid.is_empty() {
                        events.push(LifecycleEvent::TargetDestroyed {
                            target_id: tid.to_owned(),
                        });
                    }
                }
                "Target.targetDestroyed" => {
                    if let Some(tid) = ev["params"]["targetId"].as_str() {
                        events.push(LifecycleEvent::TargetDestroyed {
                            target_id: tid.to_owned(),
                        });
                    }
                }
                _ => {}
            }
        }
        events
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

impl WebSession for CdpSession {
    fn target(&self) -> &TargetRef {
        &self.target
    }

    fn capabilities(&self) -> &[Capability] {
        if self.frame_id.is_none() {
            PAGE_PRELOAD_CAPS
        } else {
            EVAL_ONLY_CAPS
        }
    }

    fn evaluate_page(&mut self, source: &str) -> Result<Value> {
        let mut params =
            json!({"expression":source,"returnByValue":true,"awaitPromise":true,"timeout":4000});
        if let Some(frame_id) = self.frame_id.clone() {
            let context_id = self.resolve_frame_main_world_context(&frame_id)?;
            params["contextId"] = json!(context_id);
        }
        let response = self.call("Runtime.evaluate", params)?;
        if let Some(exception) = response.get("exceptionDetails") {
            return Err(Error::new(
                ErrorKind::Execution,
                Phase::Execute,
                Certainty::Executed,
                format!("JavaScript failed: {exception}"),
            ));
        }
        response["result"].get("value").cloned().ok_or_else(|| {
            Error::new(
                ErrorKind::ResultEncoding,
                Phase::Decode,
                Certainty::Executed,
                "JavaScript result is not JSON serializable",
            )
        })
    }

    fn add_preload_script(&mut self, source: &str) -> Result<PreloadRegistration> {
        if self.frame_id.is_some() {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "document-start preload requires a top-level page or OOPIF target",
            ));
        }
        self.ensure_page_enabled()?;
        let res = self.call_on_session(
            None,
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": source }),
            Phase::Execute,
            Certainty::Unknown,
        )?;
        let script_id = res
            .get("identifier")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::Protocol,
                    Phase::Decode,
                    Certainty::Unknown,
                    "CDP Page.addScriptToEvaluateOnNewDocument missing identifier",
                )
            })?
            .to_owned();
        self.preload_sources
            .push((script_id.clone(), source.to_owned()));
        if !self.auto_attach_enabled
            && self
                .call_on_session(
                    None,
                    "Target.setAutoAttach",
                    json!({
                        "autoAttach": true,
                        "waitForDebuggerOnStart": true,
                        "flatten": true
                    }),
                    Phase::Execute,
                    Certainty::Unknown,
                )
                .is_ok()
        {
            self.auto_attach_enabled = true;
        }
        let _ = self.drain_lifecycle_buffer();
        Ok(PreloadRegistration { script_id })
    }

    fn remove_preload_script(&mut self, script_id: &str) -> Result<()> {
        if self.frame_id.is_some() {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "document-start preload requires a top-level page or OOPIF target",
            ));
        }
        self.call_on_session(
            None,
            "Page.removeScriptToEvaluateOnNewDocument",
            json!({ "identifier": script_id }),
            Phase::Execute,
            Certainty::Unknown,
        )?;
        self.preload_sources.retain(|(id, _)| id != script_id);
        let mut remaining = Vec::with_capacity(self.child_preloads.len());
        let mut to_remove = Vec::new();
        for entry in std::mem::take(&mut self.child_preloads) {
            if entry.0 == script_id {
                to_remove.push((entry.1, entry.2));
            } else {
                remaining.push(entry);
            }
        }
        self.child_preloads = remaining;
        for (sid, cid) in to_remove {
            let _ = self.call_on_session(
                Some(&sid),
                "Page.removeScriptToEvaluateOnNewDocument",
                json!({ "identifier": cid }),
                Phase::Execute,
                Certainty::Unknown,
            );
        }
        Ok(())
    }

    fn poll_lifecycle(&mut self, timeout: Duration) -> Result<Vec<LifecycleEvent>> {
        if self.frame_id.is_some() {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "lifecycle polling requires a top-level page or OOPIF target",
            ));
        }
        let mut out = self.drain_lifecycle_buffer();
        if !out.is_empty() || timeout.is_zero() {
            return Ok(out);
        }
        let deadline = Instant::now() + timeout;
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            let step = remaining.min(Duration::from_millis(200));
            if let Some(msg) = self
                .rpc
                .read_next_event(step, Phase::Execute, Certainty::Unknown)?
            {
                self.rpc.push_event(msg);
                out.extend(self.drain_lifecycle_buffer());
                if !out.is_empty() {
                    break;
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests;
