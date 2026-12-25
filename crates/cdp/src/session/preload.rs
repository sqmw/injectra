use super::CdpSession;
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use injectra_web::{LifecycleEvent, PreloadRegistration, PreloadSession};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

impl CdpSession {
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

impl PreloadSession for CdpSession {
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
