//! Loopback WebDriver BiDi (Gecko/Firefox) page adapter. No application names or user payloads.
mod identity;
mod session;

use identity::{
    find_owning_top_level_context, push_children, resolve_bidi_context, top_level_public_id,
};
use injectra_core::{BackendId, Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{PageContext, WEB_TARGETS_FRAMES, WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use session::{BidiConnection, COMMAND_TIMEOUT, GeckoBidiSession, validate_bidi_url};
use std::time::Duration;

const BIDI_DISCOVERY_CAPS: &[Capability] = &[WEB_TARGETS_FRAMES];
const TITLE_PROBE_TIMEOUT: Duration = Duration::from_millis(500);
const TITLE_PROBE_CAP: usize = 8;

fn is_privileged_or_unprobed_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();
    [
        "about:",
        "chrome:",
        "resource:",
        "moz-extension:",
        "view-source:",
        "javascript:",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix))
}

pub struct GeckoBidiBackend {
    port: u16,
    id: BackendId,
}

impl GeckoBidiBackend {
    pub fn new(port: u16) -> Result<Self> {
        let _ = validate_bidi_url(port)?;
        Ok(Self {
            port,
            id: BackendId::fresh(),
        })
    }

    fn fetch_tree(conn: &mut BidiConnection, phase: Phase) -> Result<Value> {
        conn.call(
            "browsingContext.getTree",
            json!({}),
            phase,
            Certainty::NotExecuted,
            COMMAND_TIMEOUT,
        )
    }

    fn contexts_from_tree(tree: &Value) -> Result<&[Value]> {
        tree.get("contexts")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::Protocol,
                    Phase::Decode,
                    Certainty::NotExecuted,
                    "browsingContext.getTree missing contexts array",
                )
            })
    }
}

impl WebBackend for GeckoBidiBackend {
    fn id(&self) -> &BackendId {
        &self.id
    }

    fn discovery_capabilities(&self) -> &[Capability] {
        BIDI_DISCOVERY_CAPS
    }

    fn targets(&self) -> Result<Vec<WebTarget>> {
        let mut conn = BidiConnection::open(self.port)?;
        let tree = Self::fetch_tree(&mut conn, Phase::Discover)?;
        let contexts = Self::contexts_from_tree(&tree)?;
        Ok(contexts
            .iter()
            .enumerate()
            .filter_map(|(index, ctx)| {
                let raw_id = ctx.get("context").and_then(Value::as_str)?;
                let url = ctx
                    .get("url")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let public_id = top_level_public_id(contexts, index, raw_id, &url);
                Some(WebTarget {
                    reference: TargetRef::new(&self.id, public_id),
                    title: url.clone(),
                    url,
                    context: PageContext::MainFrame,
                })
            })
            .collect())
    }

    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        let mut conn = BidiConnection::open(self.port)?;
        let tree = Self::fetch_tree(&mut conn, Phase::Discover)?;
        let contexts = Self::contexts_from_tree(&tree)?;
        let mut out = Vec::new();
        for (index, ctx) in contexts.iter().enumerate() {
            let Some(raw_id) = ctx.get("context").and_then(Value::as_str) else {
                continue;
            };
            let url = ctx
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let public_id = top_level_public_id(contexts, index, raw_id, &url);
            out.push(WebTarget {
                reference: TargetRef::new(&self.id, public_id.clone()),
                title: url.clone(),
                url,
                context: PageContext::MainFrame,
            });
            if let Some(children) = ctx.get("children").and_then(Value::as_array) {
                push_children(&self.id, &public_id, children, 1, &mut out);
            }
        }
        Ok(out)
    }

    fn resolve_target_titles(&self, targets: &mut [WebTarget]) -> Result<()> {
        let probe_indices: Vec<usize> = targets
            .iter()
            .enumerate()
            .filter(|(_, t)| !is_privileged_or_unprobed_url(&t.url))
            .map(|(idx, _)| idx)
            .take(TITLE_PROBE_CAP)
            .collect();
        if probe_indices.is_empty() {
            return Ok(());
        }
        let mut conn = match BidiConnection::open(self.port) {
            Ok(c) => c,
            Err(_) => return Ok(()),
        };
        let Ok(tree) = Self::fetch_tree(&mut conn, Phase::Discover) else {
            return Ok(());
        };
        let Ok(contexts) = Self::contexts_from_tree(&tree) else {
            return Ok(());
        };
        for idx in probe_indices {
            let Some(live_ctx) = resolve_bidi_context(contexts, targets[idx].reference.key())
            else {
                continue;
            };
            match conn.call(
                "script.evaluate",
                json!({
                    "expression": "typeof document !== 'undefined' && typeof document.title === 'string' ? document.title : ''",
                    "target": { "context": live_ctx },
                    "awaitPromise": false,
                    "resultOwnership": "none",
                }),
                Phase::Discover,
                Certainty::NotExecuted,
                TITLE_PROBE_TIMEOUT,
            ) {
                Ok(res) => {
                    if res.get("type").and_then(Value::as_str) == Some("success")
                        && let Some(title) = res
                            .get("result")
                            .and_then(|r| {
                                (r.get("type").and_then(Value::as_str) == Some("string"))
                                    .then(|| r.get("value").and_then(Value::as_str))
                                    .flatten()
                            })
                        && !title.is_empty()
                    {
                        targets[idx].title = title.to_owned();
                    }
                }
                Err(err) if err.kind == ErrorKind::Connection => break,
                Err(_) => {
                    // Fail-open on PolicyBlocked, Timeout, TargetNotFound, Execution, etc.
                }
            }
        }
        Ok(())
    }

    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        target.ensure_backend(&self.id)?;
        let mut conn = BidiConnection::open(self.port)?;
        let tree = Self::fetch_tree(&mut conn, Phase::Connect)?;
        let contexts = Self::contexts_from_tree(&tree)?;
        let live_context = resolve_bidi_context(contexts, target.key()).ok_or_else(|| {
            Error::prepare(
                ErrorKind::TargetNotFound,
                "target must match exactly one active BiDi browsing context; run targets again",
            )
        })?;
        let top_level_context = find_owning_top_level_context(contexts, &live_context)
            .unwrap_or_else(|| live_context.clone());
        let is_top_level = top_level_context == live_context;
        Ok(Box::new(GeckoBidiSession::new(
            conn,
            target.clone(),
            live_context,
            top_level_context,
            is_top_level,
        )))
    }
}

#[cfg(test)]
mod tests;
