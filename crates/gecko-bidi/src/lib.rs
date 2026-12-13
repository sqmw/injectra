//! Loopback WebDriver BiDi (Gecko/Firefox) page adapter. No application names or user payloads.
use injectra_core::{BackendId, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{PAGE_EVALUATE, PageContext, WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use std::{
    net::{Ipv4Addr, SocketAddr, TcpStream},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket};
use url::Url;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(10);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);

fn failure(kind: ErrorKind, phase: Phase, certainty: Certainty, message: String) -> Error {
    Error::new(kind, phase, certainty, message)
}

pub(crate) fn validate_bidi_url(port: u16) -> Result<Url> {
    if port == 0 {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugging port must be nonzero",
        ));
    }
    let raw = format!("ws://127.0.0.1:{port}/session");
    Url::parse(&raw).map_err(|e| {
        failure(
            ErrorKind::InvalidInput,
            Phase::Connect,
            Certainty::NotExecuted,
            e.to_string(),
        )
        .caused_by(e)
    })
}

struct BidiConnection {
    socket: WebSocket<TcpStream>,
    next_id: u64,
    session_active: bool,
}

impl BidiConnection {
    fn open(port: u16) -> Result<Self> {
        let url = validate_bidi_url(port)?;
        let stream = TcpStream::connect_timeout(
            &SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            CONNECT_TIMEOUT,
        )
        .map_err(|e| {
            Error::new(
                ErrorKind::Connection,
                Phase::Connect,
                Certainty::NotExecuted,
                e.to_string(),
            )
            .caused_by(e)
        })?;
        stream
            .set_read_timeout(Some(CONNECT_TIMEOUT))
            .map_err(|e| {
                Error::new(
                    ErrorKind::Connection,
                    Phase::Connect,
                    Certainty::NotExecuted,
                    e.to_string(),
                )
                .caused_by(e)
            })?;
        stream
            .set_write_timeout(Some(CONNECT_TIMEOUT))
            .map_err(|e| {
                Error::new(
                    ErrorKind::Connection,
                    Phase::Connect,
                    Certainty::NotExecuted,
                    e.to_string(),
                )
                .caused_by(e)
            })?;
        let config = tungstenite::protocol::WebSocketConfig::default()
            .max_message_size(Some(4 * 1024 * 1024))
            .max_frame_size(Some(4 * 1024 * 1024));
        let (socket, _) =
            tungstenite::client::client_with_config(url.as_str(), stream, Some(config)).map_err(
                |e| {
                    Error::new(
                        ErrorKind::Connection,
                        Phase::Connect,
                        Certainty::NotExecuted,
                        e.to_string(),
                    )
                    .caused_by(e)
                },
            )?;
        let mut conn = Self {
            socket,
            next_id: 1,
            session_active: false,
        };
        conn.call(
            "session.new",
            json!({"capabilities": {}}),
            Phase::Connect,
            Certainty::NotExecuted,
            CONNECT_TIMEOUT,
        )?;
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
        let id = self.next_id;
        self.next_id += 1;
        self.socket
            .send(Message::Text(
                json!({"id": id, "method": method, "params": params})
                    .to_string()
                    .into(),
            ))
            .map_err(|e| {
                Error::new(
                    ErrorKind::Connection,
                    Phase::Submit,
                    Certainty::NotExecuted,
                    e.to_string(),
                )
                .caused_by(e)
            })?;
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::Timeout,
                        phase,
                        default_certainty,
                        format!("WebDriver BiDi {method} timed out"),
                    )
                })?;
            self.socket
                .get_mut()
                .set_read_timeout(Some(remaining))
                .map_err(|e| {
                    Error::new(
                        ErrorKind::Connection,
                        phase,
                        default_certainty,
                        e.to_string(),
                    )
                    .caused_by(e)
                })?;
            match self.socket.read().map_err(|e| {
                let kind = match &e {
                    tungstenite::Error::Io(io)
                        if matches!(
                            io.kind(),
                            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                        ) =>
                    {
                        ErrorKind::Timeout
                    }
                    _ => ErrorKind::Connection,
                };
                Error::new(kind, phase, default_certainty, e.to_string()).caused_by(e)
            })? {
                Message::Text(text) => {
                    let response: Value = serde_json::from_str(&text).map_err(|e| {
                        Error::new(
                            ErrorKind::Protocol,
                            Phase::Decode,
                            default_certainty,
                            e.to_string(),
                        )
                        .caused_by(e)
                    })?;
                    if response.get("id").and_then(Value::as_u64) != Some(id) {
                        continue;
                    }
                    if response.get("type").and_then(Value::as_str) == Some("error") {
                        let err_code = response
                            .get("error")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown error");
                        let message = response
                            .get("message")
                            .and_then(Value::as_str)
                            .unwrap_or(err_code);
                        if matches!(err_code, "no such frame" | "no such window") {
                            return Err(Error::new(
                                ErrorKind::TargetNotFound,
                                phase,
                                Certainty::NotExecuted,
                                format!("BiDi {err_code}: {message}"),
                            ));
                        }
                        return Err(Error::new(
                            ErrorKind::Protocol,
                            phase,
                            default_certainty,
                            format!("BiDi {err_code}: {message}"),
                        ));
                    }
                    return response.get("result").cloned().ok_or_else(|| {
                        Error::new(
                            ErrorKind::Protocol,
                            Phase::Decode,
                            default_certainty,
                            "WebDriver BiDi reply missing result",
                        )
                    });
                }
                Message::Close(_) => {
                    return Err(Error::new(
                        ErrorKind::Connection,
                        phase,
                        default_certainty,
                        "WebDriver BiDi connection closed",
                    ));
                }
                Message::Ping(_) => {
                    let _ = self.socket.flush();
                }
                _ => {}
            }
        }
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
        let _ = self.socket.close(None);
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
        Ok(Box::new(GeckoBidiSession {
            conn,
            target: target.clone(),
            live_context,
        }))
    }
}

struct GeckoBidiSession {
    conn: BidiConnection,
    target: TargetRef,
    live_context: String,
}

impl WebSession for GeckoBidiSession {
    fn target(&self) -> &TargetRef {
        &self.target
    }

    fn capabilities(&self) -> &[injectra_core::Capability] {
        &[PAGE_EVALUATE]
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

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
}
