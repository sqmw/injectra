use crate::{Broker, Hello, Register, Report, broker::UNKNOWN_SESSION_MESSAGE};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

enum RouteErr {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(&'static str),
    ShuttingDown,
}

impl IntoResponse for RouteErr {
    fn into_response(self) -> Response {
        match self {
            Self::BadRequest(msg) => {
                (StatusCode::BAD_REQUEST, Json(json!({"error": msg}))).into_response()
            }
            Self::Unauthorized(msg) => (
                StatusCode::UNAUTHORIZED,
                [(header::CONNECTION, "close")],
                Json(json!({"error": msg})),
            )
                .into_response(),
            Self::Forbidden(msg) => {
                (StatusCode::FORBIDDEN, Json(json!({"error": msg}))).into_response()
            }
            Self::ShuttingDown => (
                StatusCode::SERVICE_UNAVAILABLE,
                [(header::CONNECTION, "close")],
                Json(json!({"error": "Bridge shutting down"})),
            )
                .into_response(),
        }
    }
}

fn failure(e: injectra_core::Error) -> RouteErr {
    let msg = e.to_string();
    if msg == UNKNOWN_SESSION_MESSAGE {
        RouteErr::Unauthorized(msg)
    } else {
        RouteErr::BadRequest(msg)
    }
}

fn session(h: &HeaderMap) -> std::result::Result<&str, RouteErr> {
    h.get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| RouteErr::Unauthorized("Bridge authentication required".into()))
}
fn is_loopback_host(host: &str) -> bool {
    let Some((addr, port)) = host.rsplit_once(':') else {
        return false;
    };
    let Ok(port_num) = port.parse::<u16>() else {
        return false;
    };
    port_num > 0 && matches!(addr, "127.0.0.1" | "[::1]")
}
fn guard_request(h: &HeaderMap) -> std::result::Result<(), (StatusCode, Json<Value>)> {
    if h.contains_key("origin") {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({"error":"Bridge is not a browser API"})),
        ));
    }
    let host = h.get("host").and_then(|v| v.to_str().ok()).unwrap_or("");
    if !is_loopback_host(host) {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({"error":"Bridge requires loopback IP Host header"})),
        ));
    }
    Ok(())
}
fn guard_route(h: &HeaderMap) -> std::result::Result<(), RouteErr> {
    if h.contains_key("origin") {
        return Err(RouteErr::Forbidden("Bridge is not a browser API"));
    }
    let host = h.get("host").and_then(|v| v.to_str().ok()).unwrap_or("");
    if !is_loopback_host(host) {
        return Err(RouteErr::Forbidden(
            "Bridge requires loopback IP Host header",
        ));
    }
    Ok(())
}
async fn guard_middleware(req: Request, next: Next) -> Response {
    if let Err(err) = guard_request(req.headers()) {
        return err.into_response();
    }
    next.run(req).await
}
pub fn router(broker: Arc<Broker>) -> Router {
    Router::new()
        .route("/bridge/challenge", post(challenge))
        .route("/bridge/register", post(register))
        .route("/bridge/poll", get(poll))
        .route("/bridge/report", post(report))
        .route("/bridge/disconnect", post(disconnect))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .layer(middleware::from_fn(guard_middleware))
        .with_state(broker)
}
async fn challenge(
    State(b): State<Arc<Broker>>,
    headers: HeaderMap,
    Json(h): Json<Hello>,
) -> std::result::Result<Json<Value>, RouteErr> {
    guard_route(&headers)?;
    if b.is_shutting_down() {
        return Err(RouteErr::ShuttingDown);
    }
    Ok(Json(
        serde_json::to_value(b.challenge(h).map_err(failure)?).unwrap(),
    ))
}
async fn register(
    State(b): State<Arc<Broker>>,
    headers: HeaderMap,
    Json(r): Json<Register>,
) -> std::result::Result<Json<Value>, RouteErr> {
    guard_route(&headers)?;
    if b.is_shutting_down() {
        return Err(RouteErr::ShuttingDown);
    }
    Ok(Json(
        serde_json::to_value(b.authenticate(r).map_err(failure)?).unwrap(),
    ))
}
async fn poll(
    State(b): State<Arc<Broker>>,
    headers: HeaderMap,
) -> std::result::Result<Json<Value>, RouteErr> {
    guard_route(&headers)?;
    if b.is_shutting_down() {
        return Err(RouteErr::ShuttingDown);
    }
    let token = session(&headers)?;
    b.touch(token).map_err(failure)?;
    let notify = b.poll_notifier(token).map_err(failure)?;
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let notified = notify.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if b.is_shutting_down() {
            return Err(RouteErr::ShuttingDown);
        }
        if let Some(command) = b.poll(token).map_err(failure)? {
            return Ok(Json(json!({"command":command})));
        }
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            return Ok(Json(json!({"command":null})));
        };
        if tokio::time::timeout(remaining, notified).await.is_err() {
            return Ok(Json(json!({"command":null})));
        }
    }
}
async fn report(
    State(b): State<Arc<Broker>>,
    headers: HeaderMap,
    Json(r): Json<Report>,
) -> std::result::Result<Json<Value>, RouteErr> {
    guard_route(&headers)?;
    if b.is_shutting_down() {
        return Err(RouteErr::ShuttingDown);
    }
    b.report(session(&headers)?, r).map_err(failure)?;
    Ok(Json(json!({"ok":true})))
}
async fn disconnect(
    State(b): State<Arc<Broker>>,
    headers: HeaderMap,
) -> std::result::Result<Json<Value>, RouteErr> {
    guard_route(&headers)?;
    b.disconnect(session(&headers)?);
    Ok(Json(json!({"ok":true})))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;
    use std::future::IntoFuture;
    use std::io::{Read, Write};

    #[test]
    fn guard_rejects_browser_origin_and_non_loopback_host() {
        let mut ok_v4 = HeaderMap::new();
        ok_v4.insert("host", HeaderValue::from_static("127.0.0.1:45678"));
        assert!(guard_request(&ok_v4).is_ok());

        let mut ok_v6 = HeaderMap::new();
        ok_v6.insert("host", HeaderValue::from_static("[::1]:45678"));
        assert!(guard_request(&ok_v6).is_ok());

        for bad_host in [
            "",
            "127.0.0.1",
            "127.0.0.1:0",
            "localhost:45678",
            "evil.example:45678",
            "127.0.0.1.evil.example:45678",
            "[::1]",
        ] {
            let mut h = HeaderMap::new();
            if !bad_host.is_empty() {
                h.insert("host", HeaderValue::from_str(bad_host).unwrap());
            }
            let (status, _) = guard_request(&h).unwrap_err();
            assert_eq!(status, StatusCode::FORBIDDEN, "host={bad_host:?}");
        }

        let mut with_origin = ok_v4.clone();
        with_origin.insert("origin", HeaderValue::from_static("null"));
        let (status, body) = guard_request(&with_origin).unwrap_err();
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body.0["error"], "Bridge is not a browser API");
    }

    #[tokio::test]
    async fn live_router_enforces_host_header_and_origin_guard() {
        let broker = Arc::new(Broker::new());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(axum::serve(listener, router(broker)).into_future());

        async fn send_raw(addr: std::net::SocketAddr, req: String) -> String {
            tokio::task::spawn_blocking(move || {
                let mut stream = std::net::TcpStream::connect(addr).unwrap();
                stream.write_all(req.as_bytes()).unwrap();
                let mut buf = Vec::new();
                stream.read_to_end(&mut buf).unwrap();
                String::from_utf8_lossy(&buf).into_owned()
            })
            .await
            .unwrap()
        }

        let evil = send_raw(
            addr,
            format!(
                "POST /bridge/challenge HTTP/1.1\r\nHost: rebind.attacker:{}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}",
                addr.port()
            ),
        )
        .await;
        assert!(evil.starts_with("HTTP/1.1 403"), "got: {evil}");

        let browser = send_raw(
            addr,
            format!(
                "POST /bridge/challenge HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: null\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}",
                addr.port()
            ),
        )
        .await;
        assert!(browser.starts_with("HTTP/1.1 403"), "got: {browser}");

        let valid = send_raw(
            addr,
            format!(
                "GET /bridge/poll HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
                addr.port()
            ),
        )
        .await;
        assert!(valid.starts_with("HTTP/1.1 401"), "got: {valid}");

        server.abort();
    }
}
