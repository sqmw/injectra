mod frame;
mod preload;

use injectra_core::{Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{PAGE_EVALUATE, PAGE_PRELOAD, PreloadSession, WebSession};
use injectra_ws_rpc::{RpcDialect, WsRpcClient, validate_loopback_ws_url};
use serde_json::{Value, json};
use std::time::Duration;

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

pub(super) struct CdpDialect;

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
    pub(super) rpc: WsRpcClient<CdpDialect>,
    target: TargetRef,
    pub(super) frame_id: Option<String>,
    pub(super) page_enabled: bool,
    pub(super) auto_attach_enabled: bool,
    pub(super) preload_sources: Vec<(String, String)>,
    pub(super) child_preloads: Vec<(String, String, String)>,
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

    pub(super) fn call_collecting(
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

    pub(super) fn call_on_session(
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
        let result_obj = &response["result"];
        if let Some(value) = result_obj.get("value") {
            return Ok(value.clone());
        }
        if result_obj.get("type").and_then(Value::as_str) == Some("undefined") {
            return Ok(Value::Null);
        }
        Err(Error::new(
            ErrorKind::ResultEncoding,
            Phase::Decode,
            Certainty::Executed,
            "JavaScript result is not JSON serializable",
        ))
    }

    fn as_preload(&mut self) -> Option<&mut dyn PreloadSession> {
        self.frame_id.is_none().then_some(self)
    }
}

#[cfg(test)]
mod tests;
