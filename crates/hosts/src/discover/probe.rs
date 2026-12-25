use injectra_core::{Error, ErrorKind, Result};
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn extract_flag_value(command_line: &str, flag: &str) -> Option<String> {
    let eq_prefix = format!("{flag}=");
    if let Some(pos) = command_line.find(&eq_prefix) {
        let rest = &command_line[pos + eq_prefix.len()..];
        let val = if let Some(quoted) = rest.strip_prefix('"') {
            quoted.split('"').next().unwrap_or_default()
        } else if let Some(quoted) = rest.strip_prefix('\'') {
            quoted.split('\'').next().unwrap_or_default()
        } else {
            rest.split_whitespace().next().unwrap_or_default()
        };
        if !val.is_empty() {
            return Some(val.to_owned());
        }
    }
    let sp_prefix = format!("{flag} ");
    if let Some(pos) = command_line.find(&sp_prefix) {
        let rest = command_line[pos + sp_prefix.len()..].trim_start();
        let val = if let Some(quoted) = rest.strip_prefix('"') {
            quoted.split('"').next().unwrap_or_default()
        } else if let Some(quoted) = rest.strip_prefix('\'') {
            quoted.split('\'').next().unwrap_or_default()
        } else {
            rest.split_whitespace().next().unwrap_or_default()
        };
        if !val.is_empty() && !val.starts_with('-') {
            return Some(val.to_owned());
        }
    }
    None
}

pub(super) fn read_devtools_active_port(user_data_dir: &Path) -> Option<u16> {
    let content = fs::read_to_string(user_data_dir.join("DevToolsActivePort")).ok()?;
    let first = content.lines().next()?.trim();
    first.parse::<u16>().ok().filter(|&p| p > 0)
}

pub(crate) fn extract_cdp_port(command_line: &str) -> Option<u16> {
    if let Some(raw) = extract_flag_value(command_line, "--remote-debugging-port")
        && let Ok(port) = raw.parse::<u16>()
        && port > 0
    {
        return Some(port);
    }
    if let Some(dir) = extract_flag_value(command_line, "--user-data-dir") {
        return read_devtools_active_port(Path::new(&dir));
    }
    None
}

fn http_get_loopback(port: u16, path: &str, max_bytes: usize) -> Option<String> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(250)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
    let req = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = Vec::with_capacity(max_bytes.min(2048));
    let mut chunk = [0u8; 512];
    while buf.len() < max_bytes {
        let remaining = max_bytes - buf.len();
        let to_read = remaining.min(chunk.len());
        match stream.read(&mut chunk[..to_read]) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => break,
        }
    }
    if buf.is_empty() {
        None
    } else {
        Some(String::from_utf8_lossy(&buf).into_owned())
    }
}

pub(crate) fn is_cdp_endpoint_ready(port: u16) -> bool {
    let Some(head) = http_get_loopback(port, "/json/version", 512) else {
        return false;
    };
    head.starts_with("HTTP/1.") && head.contains(" 200 ")
}

fn is_bidi_ws_session_ready(port: u16) -> bool {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
    // RFC 6455 test key -> expected Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=
    let req = format!(
        "GET /session HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut buf = [0u8; 512];
    let Ok(n) = stream.read(&mut buf) else {
        return false;
    };
    let head = String::from_utf8_lossy(&buf[..n]);
    head.starts_with("HTTP/1.1 101") && head.contains("s3pPLMBiTxaQ9kYGzzhZRbK+xOo=")
}

pub(crate) fn is_bidi_endpoint_ready(port: u16) -> bool {
    if is_bidi_ws_session_ready(port) {
        return true;
    }
    let Some(text) = http_get_loopback(port, "/status", 2048) else {
        return false;
    };
    text.starts_with("HTTP/1.")
        && text.contains(" 200 ")
        && text.contains("\"value\"")
        && text.contains("\"ready\"")
}

pub(super) fn allocate_loopback_port() -> Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    Ok(listener.local_addr()?.port())
}

pub(super) fn session_log_path(prefix: &str) -> Result<PathBuf> {
    let base = std::env::temp_dir().join("injectra-sessions");
    fs::create_dir_all(&base)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Ok(base.join(format!("{prefix}-{nanos}.log")))
}

pub(super) fn is_tcp_loopback_open(port: u16) -> bool {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(150)).is_ok()
}

pub(super) fn parse_bidi_log_port(log_path: &Path) -> Option<u16> {
    let text = fs::read_to_string(log_path).ok()?;
    let marker = "WebDriver BiDi listening on ws://127.0.0.1:";
    let pos = text.rfind(marker)?;
    let digits: String = text[pos + marker.len()..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<u16>().ok().filter(|&p| p > 0)
}

pub(super) fn unique_sandbox_profile_dir() -> Result<PathBuf> {
    let base = std::env::temp_dir().join("injectra-profiles");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    fs::create_dir_all(&base)?;
    let dir = base.join(format!("profile-{}-{nanos}", std::process::id()));
    fs::create_dir(&dir)?;
    injectra_platform_common::normalize_canonical_path(&dir)
}

pub(super) fn resolve_requested_port(requested_port: Option<u16>) -> Result<u16> {
    match requested_port {
        Some(0) => Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugging port must be nonzero",
        )),
        Some(p) => Ok(p),
        None => allocate_loopback_port(),
    }
}
