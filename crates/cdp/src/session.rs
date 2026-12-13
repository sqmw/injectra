use injectra_core::{Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{PAGE_EVALUATE, WebSession};
use serde_json::{Value, json};
use std::{
    net::{Ipv4Addr, SocketAddr, TcpStream},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket};
use url::Url;

const TIMEOUT: Duration = Duration::from_secs(5);
fn failure<E: std::error::Error + Send + Sync + 'static>(
    kind: ErrorKind,
    phase: Phase,
    certainty: Certainty,
    e: E,
) -> Error {
    Error::new(kind, phase, certainty, e.to_string()).caused_by(e)
}
fn uncertain(e: tungstenite::Error, phase: Phase) -> Error {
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
    failure(kind, phase, Certainty::Unknown, e)
}
pub(crate) fn validate_socket(address: &str, port: u16) -> Result<Url> {
    let url = Url::parse(address).map_err(|e| {
        failure(
            ErrorKind::InvalidInput,
            Phase::Connect,
            Certainty::NotExecuted,
            e,
        )
    })?;
    if url.scheme() != "ws"
        || url.host_str() != Some("127.0.0.1")
        || url.port_or_known_default() != Some(port)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || !(url.path().starts_with("/devtools/page/")
            || url.path().starts_with("/devtools/iframe/"))
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            Phase::Connect,
            Certainty::NotExecuted,
            "debugger WebSocket must be a page or iframe on the specified 127.0.0.1 port",
        ));
    }
    Ok(url)
}
pub(crate) struct CdpSession {
    socket: WebSocket<TcpStream>,
    next_id: u64,
    target: TargetRef,
    frame_id: Option<String>,
}
impl CdpSession {
    pub fn connect(address: &str, port: u16, target: TargetRef) -> Result<Self> {
        Self::connect_with_frame(address, port, target, None)
    }

    pub fn connect_with_frame(
        address: &str,
        port: u16,
        target: TargetRef,
        frame_id: Option<String>,
    ) -> Result<Self> {
        let url = validate_socket(address, port)?;
        let configure = |e| {
            failure(
                ErrorKind::Connection,
                Phase::Connect,
                Certainty::NotExecuted,
                e,
            )
        };
        let stream =
            TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), TIMEOUT)
                .map_err(configure)?;
        stream.set_read_timeout(Some(TIMEOUT)).map_err(configure)?;
        stream.set_write_timeout(Some(TIMEOUT)).map_err(configure)?;
        let config = tungstenite::protocol::WebSocketConfig::default()
            .max_message_size(Some(4 * 1024 * 1024))
            .max_frame_size(Some(4 * 1024 * 1024));
        let (socket, _) =
            tungstenite::client::client_with_config(url.as_str(), stream, Some(config)).map_err(
                |e| {
                    failure(
                        ErrorKind::Connection,
                        Phase::Connect,
                        Certainty::NotExecuted,
                        e,
                    )
                },
            )?;
        Ok(Self {
            socket,
            next_id: 1,
            target,
            frame_id,
        })
    }

    pub(crate) fn frame_tree(&mut self) -> Result<Value> {
        self.call_collecting(
            "Page.getFrameTree",
            json!({}),
            Phase::Discover,
            Certainty::NotExecuted,
        )
        .map(|(res, _)| res)
    }

    pub(crate) fn validate_frame_present(&mut self, frame_id: &str) -> Result<()> {
        let tree = self.frame_tree()?;
        if let Some(root) = tree.get("frameTree")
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
        let deadline = Instant::now() + Duration::from_millis(250);
        while Instant::now() < deadline {
            let _ = self
                .socket
                .get_mut()
                .set_read_timeout(Some(Duration::from_millis(50)));
            match self.socket.read() {
                Ok(Message::Text(text)) => {
                    if let Ok(msg) = serde_json::from_str::<Value>(&text)
                        && let Some(id) = match_default_frame_context(&msg, frame_id)
                    {
                        let _ = self.socket.get_mut().set_read_timeout(Some(TIMEOUT));
                        return Ok(id);
                    }
                }
                Ok(Message::Ping(_)) => {
                    let _ = self.socket.flush();
                }
                Ok(Message::Close(_)) => break,
                _ => {}
            }
        }
        let _ = self.socket.get_mut().set_read_timeout(Some(TIMEOUT));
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
        send_err_certainty: Certainty,
    ) -> Result<(Value, Vec<Value>)> {
        let id = self.next_id;
        self.next_id += 1;
        self.socket
            .send(Message::Text(
                json!({"id":id,"method":method,"params":params})
                    .to_string()
                    .into(),
            ))
            .map_err(|e| failure(ErrorKind::Connection, Phase::Submit, send_err_certainty, e))?;
        let deadline = Instant::now() + TIMEOUT;
        let mut events = Vec::new();
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::Timeout,
                        phase,
                        send_err_certainty,
                        "CDP command timed out",
                    )
                })?;
            self.socket
                .get_mut()
                .set_read_timeout(Some(remaining))
                .map_err(|e| failure(ErrorKind::Connection, phase, send_err_certainty, e))?;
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
                failure(kind, phase, send_err_certainty, e)
            })? {
                Message::Text(text) => {
                    let response: Value = serde_json::from_str(&text).map_err(|e| {
                        failure(ErrorKind::Protocol, Phase::Decode, send_err_certainty, e)
                    })?;
                    if response["id"].as_u64() != Some(id) {
                        if response.get("method").is_some() {
                            events.push(response);
                        }
                        continue;
                    }
                    if let Some(error) = response.get("error") {
                        return Err(Error::new(
                            ErrorKind::Protocol,
                            phase,
                            send_err_certainty,
                            format!("CDP error: {error}"),
                        ));
                    }
                    let res = response.get("result").cloned().ok_or_else(|| {
                        Error::new(
                            ErrorKind::Protocol,
                            Phase::Decode,
                            send_err_certainty,
                            "CDP reply missing result",
                        )
                    })?;
                    return Ok((res, events));
                }
                Message::Close(_) => {
                    return Err(Error::new(
                        ErrorKind::Connection,
                        phase,
                        send_err_certainty,
                        "debugger connection closed",
                    ));
                }
                Message::Ping(_) => self
                    .socket
                    .flush()
                    .map_err(|e| failure(ErrorKind::Connection, phase, send_err_certainty, e))?,
                _ => {}
            }
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        self.socket
            .send(Message::Text(
                json!({"id":id,"method":method,"params":params})
                    .to_string()
                    .into(),
            ))
            .map_err(|e| uncertain(e, Phase::Submit))?;
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::Timeout,
                        Phase::Execute,
                        Certainty::Unknown,
                        "CDP command timed out",
                    )
                })?;
            self.socket
                .get_mut()
                .set_read_timeout(Some(remaining))
                .map_err(|e| {
                    failure(ErrorKind::Connection, Phase::Execute, Certainty::Unknown, e)
                })?;
            match self
                .socket
                .read()
                .map_err(|e| uncertain(e, Phase::Execute))?
            {
                Message::Text(text) => {
                    let response: Value = serde_json::from_str(&text).map_err(|e| {
                        failure(ErrorKind::Protocol, Phase::Decode, Certainty::Unknown, e)
                    })?;
                    if response["id"].as_u64() != Some(id) {
                        continue;
                    }
                    if let Some(error) = response.get("error") {
                        // A generic protocol error does not prove the expression never ran.
                        return Err(Error::new(
                            ErrorKind::Protocol,
                            Phase::Execute,
                            Certainty::Unknown,
                            format!("CDP error: {error}"),
                        ));
                    }
                    return response.get("result").cloned().ok_or_else(|| {
                        Error::new(
                            ErrorKind::Protocol,
                            Phase::Decode,
                            Certainty::Unknown,
                            "CDP reply missing result",
                        )
                    });
                }
                Message::Close(_) => {
                    return Err(Error::new(
                        ErrorKind::Connection,
                        Phase::Execute,
                        Certainty::Unknown,
                        "debugger connection closed",
                    ));
                }
                Message::Ping(_) => self
                    .socket
                    .flush()
                    .map_err(|e| uncertain(e, Phase::Execute))?,
                _ => {}
            }
        }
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
        &[PAGE_EVALUATE]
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
}
#[cfg(test)]
mod tests;
