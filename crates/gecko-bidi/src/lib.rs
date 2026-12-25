//! Loopback WebDriver BiDi (Gecko/Firefox) page adapter. No application names or user payloads.
use injectra_core::{BackendId, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{
    LifecycleEvent, PAGE_EVALUATE, PAGE_PRELOAD, PageContext, PreloadRegistration, WebBackend,
    WebSession, WebTarget,
};
use injectra_ws_rpc::{RpcDialect, WsRpcClient, validate_loopback_ws_url};
use serde_json::{Value, json};
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(10);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
const PAGE_PRELOAD_CAPS: &[injectra_core::Capability] = &[PAGE_EVALUATE, PAGE_PRELOAD];
const EVAL_ONLY_CAPS: &[injectra_core::Capability] = &[PAGE_EVALUATE];

fn failure(kind: ErrorKind, phase: Phase, certainty: Certainty, message: String) -> Error {
    Error::new(kind, phase, certainty, message)
}

pub(crate) fn validate_bidi_url(port: u16) -> Result<String> {
    if port == 0 {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugging port must be nonzero",
        ));
    }
    let raw = format!("ws://127.0.0.1:{port}/session");
    validate_loopback_ws_url(&raw, port).map(|u| u.to_string())
}

struct BidiDialect;

impl RpcDialect for BidiDialect {
    fn build_request(&self, id: u64, method: &str, params: Value, _session: Option<&str>) -> Value {
        json!({"id": id, "method": method, "params": params})
    }

    fn is_event(&self, message: &Value) -> bool {
        message.get("type").and_then(Value::as_str) == Some("event")
            || message.get("method").is_some()
    }

    fn parse_response(&self, message: &Value, phase: Phase, certainty: Certainty) -> Result<Value> {
        if message.get("type").and_then(Value::as_str) == Some("error") {
            let err_code = message
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("unknown error");
            let text = message
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or(err_code);
            if err_code == "unsupported operation" && text.contains("System access is required") {
                return Err(Error::new(
                    ErrorKind::PolicyBlocked,
                    phase,
                    Certainty::NotExecuted,
                    format!("BiDi {err_code}: {text}"),
                ));
            }
            if matches!(err_code, "no such frame" | "no such window") {
                return Err(Error::new(
                    ErrorKind::TargetNotFound,
                    phase,
                    Certainty::NotExecuted,
                    format!("BiDi {err_code}: {text}"),
                ));
            }
            return Err(Error::new(
                ErrorKind::Protocol,
                phase,
                certainty,
                format!("BiDi {err_code}: {text}"),
            ));
        }
        message.get("result").cloned().ok_or_else(|| {
            Error::new(
                ErrorKind::Protocol,
                Phase::Decode,
                certainty,
                "WebDriver BiDi reply missing result",
            )
        })
    }

    fn timeout_message(&self, method: &str) -> String {
        format!("WebDriver BiDi {method} timed out")
    }

    fn closed_message(&self) -> &'static str {
        "WebDriver BiDi connection closed"
    }
}

struct BidiConnection {
    rpc: WsRpcClient<BidiDialect>,
    session_active: bool,
}

impl BidiConnection {
    fn open(port: u16) -> Result<Self> {
        Self::open_with_timeout(port, CONNECT_TIMEOUT)
    }

    fn open_with_timeout(port: u16, connect_timeout: Duration) -> Result<Self> {
        let raw = validate_bidi_url(port)?;
        let url = validate_loopback_ws_url(&raw, port)?;
        let rpc = WsRpcClient::connect_loopback(
            &url,
            port,
            connect_timeout,
            COMMAND_TIMEOUT,
            BidiDialect,
        )?;
        let mut conn = Self {
            rpc,
            session_active: false,
        };
        if let Err(err) = conn.call(
            "session.new",
            json!({"capabilities": {}}),
            Phase::Connect,
            Certainty::NotExecuted,
            connect_timeout,
        ) {
            if err.kind == ErrorKind::Timeout {
                conn.session_active = true;
            }
            return Err(err);
        }
        conn.session_active = true;
        Ok(conn)
    }

    fn call(
        &mut self,
        method: &str,
        params: Value,
        phase: Phase,
        default_certainty: Certainty,
        timeout: Duration,
    ) -> Result<Value> {
        self.rpc
            .call(
                None,
                method,
                params,
                phase,
                Certainty::NotExecuted,
                default_certainty,
                timeout,
                false,
            )
            .map(|(v, _)| v)
    }

    fn drain_events(&mut self) -> Vec<Value> {
        self.rpc.drain_events()
    }

    fn poll_until<T, F>(
        &mut self,
        timeout: Duration,
        phase: Phase,
        certainty: Certainty,
        mut map_batch: F,
    ) -> Result<Vec<T>>
    where
        F: FnMut(Vec<Value>) -> Vec<T>,
    {
        self.rpc.poll_until(
            timeout,
            Duration::from_millis(200),
            phase,
            certainty,
            |client| map_batch(client.drain_events()),
        )
    }

    fn end_session(&mut self) {
        if self.session_active {
            self.session_active = false;
            let _ = self.call(
                "session.end",
                json!({}),
                Phase::Connect,
                Certainty::Unknown,
                CLOSE_TIMEOUT,
            );
        }
        self.rpc.close();
    }
}

impl Drop for BidiConnection {
    fn drop(&mut self) {
        self.end_session();
    }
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
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn is_uuid_like(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 36
        && bytes[8] == b'-'
        && bytes[13] == b'-'
        && bytes[18] == b'-'
        && bytes[23] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, &b)| matches!(i, 8 | 13 | 18 | 23) || b.is_ascii_hexdigit())
}

fn top_level_public_id(contexts: &[Value], index: usize, raw_id: &str, url: &str) -> String {
    if !is_uuid_like(raw_id) {
        return raw_id.to_owned();
    }
    let occurrence = contexts[..index]
        .iter()
        .filter(|c| c.get("url").and_then(Value::as_str).unwrap_or_default() == url)
        .count();
    format!(
        "gecko-tab:{index}:{occurrence}:{:016x}",
        fnv1a64(url.as_bytes())
    )
}

fn resolve_bidi_context(contexts: &[Value], key: &str) -> Option<String> {
    if tree_contains_context(contexts, key) {
        return Some(key.to_owned());
    }
    let rest = key.strip_prefix("gecko-tab:")?;
    let mut parts = rest.split(':');
    let idx: usize = parts.next()?.parse().ok()?;
    let occ: usize = parts.next()?.parse().ok()?;
    let hash_hex = parts.next()?;
    if parts.next().is_some() || hash_hex.len() != 16 {
        return None;
    }
    let matching: Vec<(usize, &str)> = contexts
        .iter()
        .enumerate()
        .filter_map(|(i, node)| {
            let id = node.get("context").and_then(Value::as_str)?;
            let url = node.get("url").and_then(Value::as_str).unwrap_or_default();
            let h = format!("{:016x}", fnv1a64(url.as_bytes()));
            (h == hash_hex).then_some((i, id))
        })
        .collect();
    let &(matched_idx, raw_id) = matching.get(occ)?;
    if matched_idx == idx || (matching.len() == 1 && occ == 0) {
        Some(raw_id.to_owned())
    } else {
        None
    }
}

fn push_children(
    backend_id: &BackendId,
    parent_ctx_id: &str,
    children: &[Value],
    depth: u32,
    out: &mut Vec<WebTarget>,
) {
    for child in children {
        let Some(ctx_id) = child.get("context").and_then(Value::as_str) else {
            continue;
        };
        let url = child
            .get("url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        out.push(WebTarget {
            reference: TargetRef::new(backend_id, ctx_id),
            title: url.clone(),
            url,
            context: PageContext::SubFrame {
                parent_id: parent_ctx_id.to_owned(),
                frame_id: ctx_id.to_owned(),
                depth,
                name: None,
            },
        });
        if let Some(grandchildren) = child.get("children").and_then(Value::as_array) {
            push_children(backend_id, ctx_id, grandchildren, depth + 1, out);
        }
    }
}

fn find_owning_top_level_context(contexts: &[Value], live_context: &str) -> Option<String> {
    for top in contexts {
        let Some(top_id) = top.get("context").and_then(Value::as_str) else {
            continue;
        };
        if top_id == live_context {
            return Some(top_id.to_owned());
        }
        if let Some(children) = top.get("children").and_then(Value::as_array)
            && tree_contains_context(children, live_context)
        {
            return Some(top_id.to_owned());
        }
    }
    None
}

fn tree_contains_context(contexts: &[Value], wanted: &str) -> bool {
    contexts.iter().any(|node| {
        if node.get("context").and_then(Value::as_str) == Some(wanted) {
            return true;
        }
        node.get("children")
            .and_then(Value::as_array)
            .is_some_and(|children| tree_contains_context(children, wanted))
    })
}

impl WebBackend for GeckoBidiBackend {
    fn id(&self) -> &BackendId {
        &self.id
    }

    fn targets(&self) -> Result<Vec<WebTarget>> {
        let mut conn = BidiConnection::open(self.port)?;
        let tree = conn.call(
            "browsingContext.getTree",
            json!({}),
            Phase::Discover,
            Certainty::NotExecuted,
            COMMAND_TIMEOUT,
        )?;
        let contexts = tree
            .get("contexts")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                failure(
                    ErrorKind::Protocol,
                    Phase::Decode,
                    Certainty::NotExecuted,
                    "browsingContext.getTree missing contexts array".into(),
                )
            })?;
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
        let tree = conn.call(
            "browsingContext.getTree",
            json!({}),
            Phase::Discover,
            Certainty::NotExecuted,
            COMMAND_TIMEOUT,
        )?;
        let contexts = tree
            .get("contexts")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                failure(
                    ErrorKind::Protocol,
                    Phase::Decode,
                    Certainty::NotExecuted,
                    "browsingContext.getTree missing contexts array".into(),
                )
            })?;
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

    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        target.ensure_backend(&self.id)?;
        let mut conn = BidiConnection::open(self.port)?;
        let tree = conn.call(
            "browsingContext.getTree",
            json!({}),
            Phase::Connect,
            Certainty::NotExecuted,
            COMMAND_TIMEOUT,
        )?;
        let contexts = tree
            .get("contexts")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                failure(
                    ErrorKind::Protocol,
                    Phase::Decode,
                    Certainty::NotExecuted,
                    "browsingContext.getTree missing contexts array".into(),
                )
            })?;
        let live_context = resolve_bidi_context(contexts, target.key()).ok_or_else(|| {
            Error::prepare(
                ErrorKind::TargetNotFound,
                "target must match exactly one active BiDi browsing context; run targets again",
            )
        })?;
        let top_level_context = find_owning_top_level_context(contexts, &live_context)
            .unwrap_or_else(|| live_context.clone());
        let is_top_level = top_level_context == live_context;
        Ok(Box::new(GeckoBidiSession {
            conn,
            target: target.clone(),
            live_context,
            top_level_context,
            is_top_level,
            subscribed: false,
        }))
    }
}

struct GeckoBidiSession {
    conn: BidiConnection,
    target: TargetRef,
    live_context: String,
    top_level_context: String,
    is_top_level: bool,
    subscribed: bool,
}

impl GeckoBidiSession {
    fn map_lifecycle_events(buffered: Vec<Value>) -> Vec<LifecycleEvent> {
        let mut events = Vec::new();
        for ev in buffered {
            let method = ev.get("method").and_then(Value::as_str).unwrap_or("");
            let params = &ev["params"];
            match method {
                "browsingContext.domContentLoaded" => {
                    let target_id = params
                        .get("context")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    let url = params
                        .get("url")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    events.push(LifecycleEvent::Navigated { target_id, url });
                }
                "browsingContext.contextCreated" => {
                    let target_id = params
                        .get("context")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    let url = params
                        .get("url")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    events.push(LifecycleEvent::ChildAttached {
                        session_id: target_id.clone(),
                        target_id,
                        url,
                        preload_installed: true,
                    });
                }
                "browsingContext.contextDestroyed" => {
                    if let Some(target_id) = params.get("context").and_then(Value::as_str) {
                        events.push(LifecycleEvent::TargetDestroyed {
                            target_id: target_id.to_owned(),
                        });
                    }
                }
                _ => {}
            }
        }
        events
    }

    fn drain_lifecycle_buffer(&mut self) -> Vec<LifecycleEvent> {
        Self::map_lifecycle_events(self.conn.drain_events())
    }
}

impl WebSession for GeckoBidiSession {
    fn target(&self) -> &TargetRef {
        &self.target
    }

    fn capabilities(&self) -> &[injectra_core::Capability] {
        if self.is_top_level {
            PAGE_PRELOAD_CAPS
        } else {
            EVAL_ONLY_CAPS
        }
    }

    fn evaluate_page(&mut self, source: &str) -> Result<Value> {
        let wrapped = format!(
            "(async()=>{{\n  const __injectraBiDi = await (\n{source}\n  );\n  try {{ return '1:' + JSON.stringify(__injectraBiDi === undefined ? null : __injectraBiDi); }}\n  catch (e) {{ return '0:' + String(e); }}\n}})()"
        );
        let result = self.conn.call(
            "script.evaluate",
            json!({
                "expression": wrapped,
                "target": { "context": self.live_context },
                "awaitPromise": true,
                "resultOwnership": "none",
            }),
            Phase::Execute,
            Certainty::Unknown,
            COMMAND_TIMEOUT,
        )?;
        match result.get("type").and_then(Value::as_str) {
            Some("exception") => {
                let text = result["exceptionDetails"]["text"]
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| result["exceptionDetails"].to_string());
                Err(Error::new(
                    ErrorKind::Execution,
                    Phase::Execute,
                    Certainty::Executed,
                    format!("JavaScript failed: {text}"),
                ))
            }
            Some("success") => {
                let encoded = result["result"]["value"].as_str().ok_or_else(|| {
                    Error::new(
                        ErrorKind::ResultEncoding,
                        Phase::Decode,
                        Certainty::Executed,
                        "Expected serialized string result from WebDriver BiDi script.evaluate",
                    )
                })?;
                if let Some(json_str) = encoded.strip_prefix("1:") {
                    serde_json::from_str(json_str).map_err(|e| {
                        Error::new(
                            ErrorKind::ResultEncoding,
                            Phase::Decode,
                            Certainty::Executed,
                            format!("Failed to decode BiDi JSON result: {e}"),
                        )
                        .caused_by(e)
                    })
                } else {
                    let msg = encoded.strip_prefix("0:").unwrap_or(encoded);
                    Err(Error::new(
                        ErrorKind::ResultEncoding,
                        Phase::Decode,
                        Certainty::Executed,
                        format!("JavaScript result is not JSON serializable: {msg}"),
                    ))
                }
            }
            other => Err(Error::new(
                ErrorKind::Protocol,
                Phase::Decode,
                Certainty::Unknown,
                format!("Unexpected BiDi evaluation reply type: {other:?}"),
            )),
        }
    }

    fn add_preload_script(&mut self, source: &str) -> Result<PreloadRegistration> {
        if !self.is_top_level {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "WebDriver BiDi preload scripts require a top-level browsing context",
            ));
        }
        let fn_decl = format!("() => {{\n  void (\n{source}\n  );\n}}");
        let res = self.conn.call(
            "script.addPreloadScript",
            json!({
                "functionDeclaration": fn_decl,
                "contexts": [self.top_level_context],
            }),
            Phase::Execute,
            Certainty::Unknown,
            COMMAND_TIMEOUT,
        )?;
        let script_id = res
            .get("script")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::Protocol,
                    Phase::Decode,
                    Certainty::Unknown,
                    "WebDriver BiDi script.addPreloadScript missing script ID",
                )
            })?
            .to_owned();
        if !self.subscribed
            && self
                .conn
                .call(
                    "session.subscribe",
                    json!({
                        "events": [
                            "browsingContext.domContentLoaded",
                            "browsingContext.contextCreated",
                            "browsingContext.contextDestroyed"
                        ],
                        "contexts": [self.top_level_context],
                    }),
                    Phase::Execute,
                    Certainty::Unknown,
                    COMMAND_TIMEOUT,
                )
                .is_ok()
        {
            self.subscribed = true;
        }
        let _ = self.drain_lifecycle_buffer();
        Ok(PreloadRegistration { script_id })
    }

    fn remove_preload_script(&mut self, script_id: &str) -> Result<()> {
        if !self.is_top_level {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "WebDriver BiDi preload scripts require a top-level browsing context",
            ));
        }
        self.conn.call(
            "script.removePreloadScript",
            json!({ "script": script_id }),
            Phase::Execute,
            Certainty::Unknown,
            COMMAND_TIMEOUT,
        )?;
        Ok(())
    }

    fn poll_lifecycle(&mut self, timeout: Duration) -> Result<Vec<LifecycleEvent>> {
        if !self.is_top_level {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "WebDriver BiDi lifecycle polling requires a top-level browsing context",
            ));
        }
        self.conn.poll_until(
            timeout,
            Phase::Execute,
            Certainty::Unknown,
            Self::map_lifecycle_events,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, TcpStream};
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    use tungstenite::Message;

    #[test]
    fn bidi_backend_handles_frames_eval_errors_and_releases_session_on_drop() {
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let session_ended_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let stop_flag = Arc::new(AtomicBool::new(false));
        let ended_counter = session_ended_count.clone();
        let stop_server = stop_flag.clone();

        let server = std::thread::spawn(move || {
            while !stop_server.load(Ordering::Relaxed) {
                let Ok((stream, _)) = listener.accept() else {
                    break;
                };
                if stop_server.load(Ordering::Relaxed) {
                    break;
                }
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let Ok(mut ws) = tungstenite::accept(stream) else {
                    continue;
                };
                while let Ok(msg) = ws.read() {
                    if msg.is_close() {
                        break;
                    }
                    let Ok(text) = msg.to_text() else { continue };
                    let req: Value = serde_json::from_str(text).unwrap();
                    let id = req["id"].clone();
                    match req["method"].as_str().unwrap_or("") {
                        "session.new" => {
                            ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{"sessionId":"s1","capabilities":{}}})
                                    .to_string()
                                    .into(),
                            ))
                            .unwrap();
                        }
                        "session.end" => {
                            ended_counter.fetch_add(1, Ordering::Relaxed);
                            ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{}})
                                    .to_string()
                                    .into(),
                            ))
                            .unwrap();
                            break;
                        }
                        "browsingContext.getTree" => {
                            ws.send(Message::Text(
                                json!({
                                    "type": "success",
                                    "id": id,
                                    "result": {
                                        "contexts": [{
                                            "context": "CTX-MAIN",
                                            "url": "http://127.0.0.1/main",
                                            "children": [{
                                                "context": "CTX-SUB",
                                                "url": "http://127.0.0.1/sub",
                                                "children": []
                                            }]
                                        }]
                                    }
                                })
                                .to_string()
                                .into(),
                            ))
                            .unwrap();
                        }
                        "script.evaluate" => {
                            let ctx = req["params"]["target"]["context"].as_str().unwrap_or("");
                            let expr = req["params"]["expression"].as_str().unwrap_or("");
                            if ctx == "CTX-MISSING" {
                                ws.send(Message::Text(
                                    json!({"type":"error","id":id,"error":"no such frame","message":"missing"})
                                        .to_string()
                                        .into(),
                                ))
                                .unwrap();
                            } else if expr.contains("throw-policy") {
                                ws.send(Message::Text(
                                    json!({
                                        "type":"success","id":id,
                                        "result":{"type":"exception","exceptionDetails":{"text":"Error: [injectra:policy:trusted-types] blocked"}}
                                    })
                                    .to_string()
                                    .into(),
                                ))
                                .unwrap();
                            } else if expr.contains("unencodable") {
                                ws.send(Message::Text(
                                    json!({"type":"success","id":id,"result":{"type":"success","result":{"type":"string","value":"0:TypeError: BigInt"}}})
                                        .to_string()
                                        .into(),
                                ))
                                .unwrap();
                            } else {
                                ws.send(Message::Text(
                                    json!({"type":"success","id":id,"result":{"type":"success","result":{"type":"string","value":format!("1:{{\"ctx\":\"{ctx}\"}}")}}})
                                        .to_string()
                                        .into(),
                                ))
                                .unwrap();
                            }
                        }
                        _ => {}
                    }
                }
            }
        });

        let backend = GeckoBidiBackend::new(port).unwrap();
        let top = backend.targets().unwrap();
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].reference.key(), "CTX-MAIN");

        let all = backend.targets_with_frames().unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(
            all[1].context,
            PageContext::SubFrame {
                parent_id: "CTX-MAIN".into(),
                frame_id: "CTX-SUB".into(),
                depth: 1,
                name: None,
            }
        );

        assert_eq!(
            injectra_application::eval(&backend, &all[1].reference, "'ok'").unwrap(),
            json!({"ctx": "CTX-SUB"})
        );
        let policy_err =
            injectra_application::eval(&backend, &all[0].reference, "throw-policy").unwrap_err();
        assert_eq!(
            (policy_err.kind, policy_err.certainty),
            (ErrorKind::PolicyBlocked, Certainty::Executed)
        );
        let enc_err =
            injectra_application::eval(&backend, &all[0].reference, "unencodable").unwrap_err();
        assert_eq!(
            (enc_err.kind, enc_err.certainty),
            (ErrorKind::ResultEncoding, Certainty::Executed)
        );

        assert_eq!(
            injectra_application::eval(
                &backend,
                &TargetRef::new(backend.id(), "CTX-MISSING"),
                "'x'"
            )
            .unwrap_err()
            .certainty,
            Certainty::NotExecuted
        );
        assert!(session_ended_count.load(Ordering::Relaxed) >= 5);

        stop_flag.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, port));
        server.join().unwrap();
    }

    #[test]
    fn rotates_top_level_session_uuids_across_stateless_calls_and_fails_closed_on_navigation() {
        let contexts_v1 = json!([{
            "context": "edcaeab6-dd2b-499c-bf18-4ac64ce29ba4",
            "url": "http://127.0.0.1:9999/frames",
            "children": [{
                "context": "27917287425",
                "url": "http://127.0.0.1:9999/subframe",
                "children": []
            }]
        }]);
        let contexts_v2 = json!([{
            "context": "dfc3f7f6-af30-4a47-862a-f1aa3affc0f2",
            "url": "http://127.0.0.1:9999/frames",
            "children": [{
                "context": "27917287425",
                "url": "http://127.0.0.1:9999/subframe",
                "children": []
            }]
        }]);
        let contexts_navigated = json!([{
            "context": "dfc3f7f6-af30-4a47-862a-f1aa3affc0f2",
            "url": "http://127.0.0.1:9999/other",
            "children": []
        }]);

        let tab_key = top_level_public_id(
            contexts_v1.as_array().unwrap(),
            0,
            "edcaeab6-dd2b-499c-bf18-4ac64ce29ba4",
            "http://127.0.0.1:9999/frames",
        );
        assert!(tab_key.starts_with("gecko-tab:0:0:"));
        assert_eq!(
            resolve_bidi_context(contexts_v2.as_array().unwrap(), &tab_key).as_deref(),
            Some("dfc3f7f6-af30-4a47-862a-f1aa3affc0f2")
        );
        assert_eq!(
            resolve_bidi_context(contexts_v2.as_array().unwrap(), "27917287425").as_deref(),
            Some("27917287425")
        );
        assert_eq!(
            resolve_bidi_context(contexts_navigated.as_array().unwrap(), &tab_key),
            None
        );
    }

    #[test]
    fn bidi_preload_lifecycle_and_system_access_policy_mapping_work() {
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_server = stop_flag.clone();

        let server = std::thread::spawn(move || {
            while !stop_server.load(Ordering::Relaxed) {
                let Ok((stream, _)) = listener.accept() else {
                    break;
                };
                if stop_server.load(Ordering::Relaxed) {
                    break;
                }
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let Ok(mut ws) = tungstenite::accept(stream) else {
                    continue;
                };
                while let Ok(msg) = ws.read() {
                    if msg.is_close() {
                        break;
                    }
                    let Ok(text) = msg.to_text() else { continue };
                    let req: Value = serde_json::from_str(text).unwrap();
                    let id = req["id"].clone();
                    match req["method"].as_str().unwrap_or("") {
                        "session.new" => {
                            ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{"sessionId":"s-pre","capabilities":{}}})
                                    .to_string()
                                    .into(),
                            ))
                            .unwrap();
                        }
                        "session.end" => {
                            ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{}})
                                    .to_string()
                                    .into(),
                            ))
                            .unwrap();
                            break;
                        }
                        "browsingContext.getTree" => {
                            ws.send(Message::Text(
                                json!({
                                    "type": "success",
                                    "id": id,
                                    "result": {
                                        "contexts": [{ "context": "CTX-TOP", "url": "about:home", "children": [] }]
                                    }
                                })
                                .to_string()
                                .into(),
                            ))
                            .unwrap();
                        }
                        "script.evaluate" => {
                            ws.send(Message::Text(
                                json!({
                                    "type": "error",
                                    "id": id,
                                    "error": "unsupported operation",
                                    "message": "System access is required. Start LibreWolf with the \"MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1\" environment variable set to enable it."
                                })
                                .to_string()
                                .into(),
                            ))
                            .unwrap();
                        }
                        "script.addPreloadScript" => {
                            assert!(
                                req["params"]["functionDeclaration"]
                                    .as_str()
                                    .unwrap_or("")
                                    .starts_with("() => {")
                            );
                            assert_eq!(req["params"]["contexts"], json!(["CTX-TOP"]));
                            ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{"script":"bidi-pre-1"}})
                                    .to_string()
                                    .into(),
                            ))
                            .unwrap();
                        }
                        "session.subscribe" => {
                            ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{}})
                                    .to_string()
                                    .into(),
                            ))
                            .unwrap();
                            ws.send(Message::Text(
                                json!({
                                    "type": "event",
                                    "method": "browsingContext.domContentLoaded",
                                    "params": { "context": "CTX-TOP", "url": "https://example.test/" }
                                })
                                .to_string()
                                .into(),
                            ))
                            .unwrap();
                        }
                        "script.removePreloadScript" => {
                            assert_eq!(req["params"]["script"], json!("bidi-pre-1"));
                            ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{}})
                                    .to_string()
                                    .into(),
                            ))
                            .unwrap();
                        }
                        _ => {}
                    }
                }
            }
        });

        let backend = GeckoBidiBackend::new(port).unwrap();
        let target = TargetRef::new(backend.id(), "CTX-TOP");

        let sys_err = injectra_application::eval(&backend, &target, "'ok'").unwrap_err();
        assert_eq!(
            (sys_err.kind, sys_err.certainty),
            (ErrorKind::PolicyBlocked, Certainty::NotExecuted)
        );

        let mut sess = backend.connect(&target).unwrap();
        assert!(sess.capabilities().contains(&PAGE_PRELOAD));
        let reg = sess.add_preload_script("1").unwrap();
        assert_eq!(reg.script_id, "bidi-pre-1");
        let events = sess.poll_lifecycle(Duration::from_millis(100)).unwrap();
        assert_eq!(
            events,
            vec![LifecycleEvent::Navigated {
                target_id: "CTX-TOP".into(),
                url: "https://example.test/".into(),
            }]
        );
        sess.remove_preload_script(&reg.script_id).unwrap();
        drop(sess);

        stop_flag.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, port));
        server.join().unwrap();
    }

    #[test]
    fn session_new_timeout_attempts_session_end_on_drop() {
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let saw_session_end = Arc::new(AtomicBool::new(false));
        let saw_flag = Arc::clone(&saw_session_end);

        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            while let Ok(msg) = ws.read() {
                if let Message::Text(text) = msg {
                    let req: Value = serde_json::from_str(&text).unwrap();
                    let id = req["id"].as_u64().unwrap();
                    match req["method"].as_str().unwrap_or("") {
                        "session.new" => {
                            std::thread::sleep(Duration::from_millis(250));
                            let _ = ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{"sessionId":"late","capabilities":{}}})
                                    .to_string()
                                    .into(),
                            ));
                        }
                        "session.end" => {
                            saw_flag.store(true, Ordering::Relaxed);
                            let _ = ws.send(Message::Text(
                                json!({"type":"success","id":id,"result":{}})
                                    .to_string()
                                    .into(),
                            ));
                            break;
                        }
                        _ => {}
                    }
                }
            }
        });

        let err = match BidiConnection::open_with_timeout(port, Duration::from_millis(120)) {
            Ok(_) => panic!("expected session.new timeout"),
            Err(err) => err,
        };
        assert_eq!((err.kind, err.phase), (ErrorKind::Timeout, Phase::Connect));
        server.join().unwrap();
        assert!(saw_session_end.load(Ordering::Relaxed));
    }
}
