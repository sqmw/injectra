use injectra_core::{Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{
    LifecycleEvent, PAGE_EVALUATE, PAGE_PRELOAD, PreloadRegistration, PreloadSession, WebSession,
};
use injectra_ws_rpc::{RpcDialect, WsRpcClient, validate_loopback_ws_url};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub(crate) const COMMAND_TIMEOUT: Duration = Duration::from_secs(10);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
const PAGE_PRELOAD_CAPS: &[Capability] = &[PAGE_EVALUATE, PAGE_PRELOAD];
const EVAL_ONLY_CAPS: &[Capability] = &[PAGE_EVALUATE];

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

pub(crate) struct BidiConnection {
    rpc: WsRpcClient<BidiDialect>,
    session_active: bool,
}

impl BidiConnection {
    pub(crate) fn open(port: u16) -> Result<Self> {
        Self::open_with_timeout(port, CONNECT_TIMEOUT)
    }

    pub(crate) fn open_with_timeout(port: u16, connect_timeout: Duration) -> Result<Self> {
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

    pub(crate) fn call(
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

    pub(crate) fn drain_events(&mut self) -> Vec<Value> {
        self.rpc.drain_events()
    }

    pub(crate) fn poll_until<T, F>(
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

pub(crate) type ConnectionPool = Arc<Mutex<Option<BidiConnection>>>;

pub(crate) fn return_pooled_connection(pool: &ConnectionPool, conn: BidiConnection) {
    let mut slot = pool.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_none() {
        *slot = Some(conn);
    }
    // Otherwise `conn` drops here and sends `session.end`.
}

pub(crate) struct GeckoBidiSession {
    conn: Option<BidiConnection>,
    pool: ConnectionPool,
    target: TargetRef,
    live_context: String,
    top_level_context: String,
    is_top_level: bool,
    subscribed: bool,
    poisoned: bool,
    used_preload: bool,
}

impl GeckoBidiSession {
    pub(crate) fn new(
        conn: BidiConnection,
        pool: ConnectionPool,
        target: TargetRef,
        live_context: String,
        top_level_context: String,
        is_top_level: bool,
    ) -> Self {
        Self {
            conn: Some(conn),
            pool,
            target,
            live_context,
            top_level_context,
            is_top_level,
            subscribed: false,
            poisoned: false,
            used_preload: false,
        }
    }

    fn conn_mut(&mut self) -> &mut BidiConnection {
        self.conn
            .as_mut()
            .expect("GeckoBidiSession connection is present until Drop")
    }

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
        Self::map_lifecycle_events(self.conn_mut().drain_events())
    }
}

impl Drop for GeckoBidiSession {
    fn drop(&mut self) {
        if !self.poisoned
            && !self.used_preload
            && let Some(conn) = self.conn.take()
        {
            return_pooled_connection(&self.pool, conn);
        }
    }
}

impl WebSession for GeckoBidiSession {
    fn target(&self) -> &TargetRef {
        &self.target
    }

    fn capabilities(&self) -> &[Capability] {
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
        let live_context = self.live_context.clone();
        let result = match self.conn_mut().call(
            "script.evaluate",
            json!({
                "expression": wrapped,
                "target": { "context": live_context },
                "awaitPromise": true,
                "resultOwnership": "none",
            }),
            Phase::Execute,
            Certainty::Unknown,
            COMMAND_TIMEOUT,
        ) {
            Ok(res) => res,
            Err(err) => {
                self.poisoned = true;
                return Err(err);
            }
        };
        match result.get("type").and_then(Value::as_str) {
            Some("exception") => {
                self.poisoned = true;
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
                    self.poisoned = true;
                    Error::new(
                        ErrorKind::ResultEncoding,
                        Phase::Decode,
                        Certainty::Executed,
                        "Expected serialized string result from WebDriver BiDi script.evaluate",
                    )
                })?;
                if let Some(json_str) = encoded.strip_prefix("1:") {
                    serde_json::from_str(json_str).map_err(|e| {
                        self.poisoned = true;
                        Error::new(
                            ErrorKind::ResultEncoding,
                            Phase::Decode,
                            Certainty::Executed,
                            format!("Failed to decode BiDi JSON result: {e}"),
                        )
                        .caused_by(e)
                    })
                } else {
                    self.poisoned = true;
                    let msg = encoded.strip_prefix("0:").unwrap_or(encoded);
                    Err(Error::new(
                        ErrorKind::ResultEncoding,
                        Phase::Decode,
                        Certainty::Executed,
                        format!("JavaScript result is not JSON serializable: {msg}"),
                    ))
                }
            }
            other => {
                self.poisoned = true;
                Err(Error::new(
                    ErrorKind::Protocol,
                    Phase::Decode,
                    Certainty::Unknown,
                    format!("Unexpected BiDi evaluation reply type: {other:?}"),
                ))
            }
        }
    }

    fn as_preload(&mut self) -> Option<&mut dyn PreloadSession> {
        self.is_top_level.then_some(self)
    }
}

impl PreloadSession for GeckoBidiSession {
    fn add_preload_script(&mut self, source: &str) -> Result<PreloadRegistration> {
        self.used_preload = true;
        if !self.is_top_level {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "WebDriver BiDi preload scripts require a top-level browsing context",
            ));
        }
        let fn_decl = format!("() => {{\n  void (\n{source}\n  );\n}}");
        let top = self.top_level_context.clone();
        let res = self.conn_mut().call(
            "script.addPreloadScript",
            json!({
                "functionDeclaration": fn_decl,
                "contexts": [top],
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
        if !self.subscribed {
            let top = self.top_level_context.clone();
            if self
                .conn_mut()
                .call(
                    "session.subscribe",
                    json!({
                        "events": [
                            "browsingContext.domContentLoaded",
                            "browsingContext.contextCreated",
                            "browsingContext.contextDestroyed"
                        ],
                        "contexts": [top],
                    }),
                    Phase::Execute,
                    Certainty::Unknown,
                    COMMAND_TIMEOUT,
                )
                .is_ok()
            {
                self.subscribed = true;
            }
        }
        let _ = self.drain_lifecycle_buffer();
        Ok(PreloadRegistration { script_id })
    }

    fn remove_preload_script(&mut self, script_id: &str) -> Result<()> {
        self.used_preload = true;
        if !self.is_top_level {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "WebDriver BiDi preload scripts require a top-level browsing context",
            ));
        }
        self.conn_mut().call(
            "script.removePreloadScript",
            json!({ "script": script_id }),
            Phase::Execute,
            Certainty::Unknown,
            COMMAND_TIMEOUT,
        )?;
        Ok(())
    }

    fn poll_lifecycle(&mut self, timeout: Duration) -> Result<Vec<LifecycleEvent>> {
        self.used_preload = true;
        if !self.is_top_level {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "WebDriver BiDi lifecycle polling requires a top-level browsing context",
            ));
        }
        self.conn_mut().poll_until(
            timeout,
            Phase::Execute,
            Certainty::Unknown,
            Self::map_lifecycle_events,
        )
    }
}
