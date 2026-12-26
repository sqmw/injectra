//! Shared loopback WebSocket JSON-RPC transport (Template Method + Strategy via `RpcDialect`).
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use serde_json::Value;
use std::{
    net::{Ipv4Addr, SocketAddr, TcpStream},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket};
pub use url::Url;

const MAX_WS_BYTES: usize = 4 * 1024 * 1024;

pub fn transport_error(e: tungstenite::Error, phase: Phase, certainty: Certainty) -> Error {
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
    Error::new(kind, phase, certainty, e.to_string()).caused_by(e)
}

fn failure<E: std::error::Error + Send + Sync + 'static>(
    kind: ErrorKind,
    phase: Phase,
    certainty: Certainty,
    e: E,
) -> Error {
    Error::new(kind, phase, certainty, e.to_string()).caused_by(e)
}

/// Validate that a WebSocket URL strictly targets `ws://127.0.0.1` or `ws://localhost` on `expected_port`.
pub fn validate_loopback_ws_url(address: &str, expected_port: u16) -> Result<Url> {
    if expected_port == 0 {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugging port must be nonzero",
        ));
    }
    let url = Url::parse(address).map_err(|e| {
        failure(
            ErrorKind::InvalidInput,
            Phase::Connect,
            Certainty::NotExecuted,
            e,
        )
    })?;
    if url.scheme() != "ws"
        || !matches!(url.host_str(), Some("127.0.0.1" | "localhost"))
        || url.port_or_known_default() != Some(expected_port)
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugger socket must be a loopback ws URL on the configured port",
        ));
    }
    Ok(url)
}

/// Protocol dialect Strategy supplied by concrete WebSocket JSON-RPC backends (CDP, Gecko BiDi, etc.).
pub trait RpcDialect {
    fn build_request(&self, id: u64, method: &str, params: Value, session: Option<&str>) -> Value;
    fn is_event(&self, message: &Value) -> bool;
    fn parse_response(&self, message: &Value, phase: Phase, certainty: Certainty) -> Result<Value>;
    fn timeout_message(&self, method: &str) -> String;
    fn closed_message(&self) -> &'static str;
}

pub struct WsRpcClient<D: RpcDialect> {
    socket: WebSocket<TcpStream>,
    next_id: u64,
    default_timeout: Duration,
    pending_events: Vec<Value>,
    dialect: D,
}

impl<D: RpcDialect> WsRpcClient<D> {
    pub fn connect_loopback(
        url: &Url,
        port: u16,
        connect_timeout: Duration,
        default_timeout: Duration,
        dialect: D,
    ) -> Result<Self> {
        let connect_err = |e: std::io::Error| {
            failure(
                ErrorKind::Connection,
                Phase::Connect,
                Certainty::NotExecuted,
                e,
            )
        };
        let stream = TcpStream::connect_timeout(
            &SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            connect_timeout,
        )
        .map_err(connect_err)?;
        stream
            .set_read_timeout(Some(connect_timeout))
            .map_err(connect_err)?;
        stream
            .set_write_timeout(Some(connect_timeout))
            .map_err(connect_err)?;
        let config = tungstenite::protocol::WebSocketConfig::default()
            .max_message_size(Some(MAX_WS_BYTES))
            .max_frame_size(Some(MAX_WS_BYTES));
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
            default_timeout,
            pending_events: Vec::new(),
            dialect,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn call(
        &mut self,
        session_id: Option<&str>,
        method: &str,
        params: Value,
        phase: Phase,
        send_certainty: Certainty,
        reply_certainty: Certainty,
        timeout: Duration,
        collect_events: bool,
    ) -> Result<(Value, Vec<Value>)> {
        let id = self.next_id;
        self.next_id += 1;
        let payload = self.dialect.build_request(id, method, params, session_id);
        let send_phase = if matches!(phase, Phase::Execute) {
            Phase::Submit
        } else {
            phase
        };
        self.socket
            .send(Message::Text(payload.to_string().into()))
            .map_err(|e| failure(ErrorKind::Connection, send_phase, send_certainty, e))?;

        let deadline = Instant::now() + timeout;
        let mut collected = Vec::new();
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::Timeout,
                        phase,
                        reply_certainty,
                        self.dialect.timeout_message(method),
                    )
                })?;
            self.socket
                .get_mut()
                .set_read_timeout(Some(remaining))
                .map_err(|e| failure(ErrorKind::Connection, phase, reply_certainty, e))?;
            let read_res = self.socket.read();
            let _ = self
                .socket
                .get_mut()
                .set_read_timeout(Some(self.default_timeout));
            let msg = match read_res {
                Ok(msg) => msg,
                Err(tungstenite::Error::Io(io)) if io.kind() == std::io::ErrorKind::Interrupted => {
                    continue;
                }
                Err(e) => return Err(transport_error(e, phase, reply_certainty)),
            };
            match msg {
                Message::Text(text) => {
                    let response: Value = serde_json::from_str(&text).map_err(|e| {
                        failure(ErrorKind::Protocol, Phase::Decode, reply_certainty, e)
                    })?;
                    if response.get("id").and_then(Value::as_u64) != Some(id) {
                        if self.dialect.is_event(&response) {
                            if collect_events {
                                collected.push(response.clone());
                            }
                            self.pending_events.push(response);
                        }
                        continue;
                    }
                    let result = self
                        .dialect
                        .parse_response(&response, phase, reply_certainty)?;
                    return Ok((result, collected));
                }
                Message::Close(_) => {
                    return Err(Error::new(
                        ErrorKind::Connection,
                        phase,
                        reply_certainty,
                        self.dialect.closed_message(),
                    ));
                }
                Message::Ping(_) => self
                    .socket
                    .flush()
                    .map_err(|e| failure(ErrorKind::Connection, phase, reply_certainty, e))?,
                _ => {}
            }
        }
    }

    pub fn drain_events(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.pending_events)
    }

    pub fn push_event(&mut self, event: Value) {
        self.pending_events.push(event);
    }

    /// Wait up to `timeout` for a single event satisfying `matcher`, buffering all other protocol events.
    pub fn wait_for_event<T, F>(
        &mut self,
        timeout: Duration,
        step_cap: Duration,
        mut matcher: F,
    ) -> Option<T>
    where
        F: FnMut(&Value) -> Option<T>,
    {
        let deadline = Instant::now() + timeout;
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            let step = remaining.min(step_cap);
            let _ = self.socket.get_mut().set_read_timeout(Some(step));
            let read_res = self.socket.read();
            let _ = self
                .socket
                .get_mut()
                .set_read_timeout(Some(self.default_timeout));
            match read_res {
                Ok(Message::Text(text)) => {
                    if let Ok(msg) = serde_json::from_str::<Value>(&text) {
                        if let Some(hit) = matcher(&msg) {
                            return Some(hit);
                        }
                        if self.dialect.is_event(&msg) {
                            self.pending_events.push(msg);
                        }
                    }
                }
                Ok(Message::Ping(_)) => {
                    let _ = self.socket.flush();
                }
                Ok(Message::Close(_)) => break,
                _ => {}
            }
        }
        None
    }

    /// Read up to one incoming protocol event within `step`, returning `Ok(None)` on read timeout.
    pub fn read_next_event(
        &mut self,
        step: Duration,
        phase: Phase,
        certainty: Certainty,
    ) -> Result<Option<Value>> {
        let _ = self.socket.get_mut().set_read_timeout(Some(step));
        let read_res = self.socket.read();
        let _ = self
            .socket
            .get_mut()
            .set_read_timeout(Some(self.default_timeout));
        match read_res {
            Ok(Message::Text(text)) => {
                if let Ok(msg) = serde_json::from_str::<Value>(&text)
                    && self.dialect.is_event(&msg)
                {
                    return Ok(Some(msg));
                }
                Ok(None)
            }
            Ok(Message::Ping(_)) => {
                self.socket
                    .flush()
                    .map_err(|e| transport_error(e, phase, certainty))?;
                Ok(None)
            }
            Ok(Message::Close(_)) => Err(Error::new(
                ErrorKind::Connection,
                phase,
                certainty,
                self.dialect.closed_message(),
            )),
            Err(tungstenite::Error::Io(io))
                if matches!(
                    io.kind(),
                    std::io::ErrorKind::TimedOut
                        | std::io::ErrorKind::WouldBlock
                        | std::io::ErrorKind::Interrupted
                ) =>
            {
                Ok(None)
            }
            Err(e) => Err(transport_error(e, phase, certainty)),
            Ok(_) => Ok(None),
        }
    }

    /// Poll incoming socket frames up to `timeout` until `drain` yields at least one item or timeout expires.
    pub fn poll_until<T, F>(
        &mut self,
        timeout: Duration,
        step_cap: Duration,
        phase: Phase,
        certainty: Certainty,
        mut drain: F,
    ) -> Result<Vec<T>>
    where
        F: FnMut(&mut Self) -> Vec<T>,
    {
        let mut out = drain(self);
        if !out.is_empty() || timeout.is_zero() {
            return Ok(out);
        }
        let deadline = Instant::now() + timeout;
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            let step = remaining.min(step_cap);
            if let Some(msg) = self.read_next_event(step, phase, certainty)? {
                self.pending_events.push(msg);
                out.extend(drain(self));
                if !out.is_empty() {
                    break;
                }
            }
        }
        Ok(out)
    }

    pub fn close(&mut self) {
        let _ = self.socket.close(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_loopback_ws_urls_and_rejects_remote_or_wrong_port() {
        assert!(validate_loopback_ws_url("ws://127.0.0.1:9222/devtools/page/1", 9222).is_ok());
        assert!(validate_loopback_ws_url("ws://localhost:9222/session", 9222).is_ok());
        assert!(validate_loopback_ws_url("ws://127.0.0.1:9223/session", 9222).is_err());
        assert!(validate_loopback_ws_url("wss://127.0.0.1:9222/session", 9222).is_err());
        assert!(validate_loopback_ws_url("ws://example.com:9222/session", 9222).is_err());
        assert!(validate_loopback_ws_url("ws://user@127.0.0.1:9222/session", 9222).is_err());
        assert!(validate_loopback_ws_url("ws://127.0.0.1:0/session", 0).is_err());
    }

    #[test]
    fn transport_error_maps_timeout_vs_connection_and_preserves_cause_chain() {
        let conn = transport_error(
            tungstenite::Error::ConnectionClosed,
            Phase::Execute,
            Certainty::Unknown,
        );
        assert_eq!(
            (conn.kind, conn.phase, conn.certainty),
            (ErrorKind::Connection, Phase::Execute, Certainty::Unknown)
        );
        assert!(std::error::Error::source(&conn).is_some());

        let timeout = transport_error(
            tungstenite::Error::Io(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "timed out",
            )),
            Phase::Execute,
            Certainty::NotExecuted,
        );
        assert_eq!(
            (timeout.kind, timeout.certainty),
            (ErrorKind::Timeout, Certainty::NotExecuted)
        );
        assert!(std::error::Error::source(&timeout).is_some());
    }
}
