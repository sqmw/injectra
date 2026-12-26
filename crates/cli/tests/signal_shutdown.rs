//! Process-isolated signal shutdown & single-slot WebDriver BiDi release tests.
//!
//! Spawns the compiled `injectra` binary against an in-process single-slot mock
//! WebDriver BiDi WebSocket server (pure stdlib + RFC 6455 SHA-1 handshake, zero new deps)
//! to verify:
//! - Unix `SIGINT` / `SIGTERM` graceful teardown (`removePreloadScript` + `session.end` + `dev.lock`).
//! - Unix double-`SIGTERM` escape hatch (exits `143` instead of hanging when teardown blocks).
//! - Windows `CREATE_NEW_PROCESS_GROUP` + `CTRL_BREAK_EVENT` graceful teardown.

use fs2::FileExt;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

struct MockBidiState {
    active_sessions: AtomicUsize,
    ended_sessions: AtomicUsize,
    removed_preloads: AtomicUsize,
    stall_remove_preload: AtomicBool,
    stop_server: AtomicBool,
    applied_bundles: Mutex<Vec<String>>,
}

struct MockBidiServer {
    port: u16,
    state: Arc<MockBidiState>,
    handle: Option<thread::JoinHandle<()>>,
}

impl MockBidiServer {
    fn start(stall_remove_preload: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock bidi listener");
        listener.set_nonblocking(true).expect("set nonblocking");
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(MockBidiState {
            active_sessions: AtomicUsize::new(0),
            ended_sessions: AtomicUsize::new(0),
            removed_preloads: AtomicUsize::new(0),
            stall_remove_preload: AtomicBool::new(stall_remove_preload),
            stop_server: AtomicBool::new(false),
            applied_bundles: Mutex::new(Vec::new()),
        });
        let s = state.clone();
        let handle = thread::spawn(move || {
            while !s.stop_server.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let st = s.clone();
                        thread::spawn(move || handle_bidi_client(stream, st));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            port,
            state,
            handle: Some(handle),
        }
    }
}

impl Drop for MockBidiServer {
    fn drop(&mut self) {
        self.state.stop_server.store(true, Ordering::Release);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn handle_bidi_client(mut stream: TcpStream, state: Arc<MockBidiState>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    if !ws_handshake(&mut stream) {
        return;
    }
    let mut owns_session = false;
    while !state.stop_server.load(Ordering::Acquire) {
        let Some(text) = ws_read_text(&mut stream) else {
            break;
        };
        let Ok(req) = serde_json::from_str::<Value>(&text) else {
            break;
        };
        let id = req.get("id").and_then(Value::as_u64).unwrap_or(0);
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        let reply = match method {
            "session.new" => {
                if state
                    .active_sessions
                    .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
                {
                    owns_session = true;
                    json!({
                        "type": "success",
                        "id": id,
                        "result": { "sessionId": "mock-bidi-1", "capabilities": {} }
                    })
                } else {
                    json!({
                        "type": "error",
                        "id": id,
                        "error": "session not created",
                        "message": "Maximum number of active sessions"
                    })
                }
            }
            "session.end" => {
                if owns_session {
                    state.active_sessions.store(0, Ordering::Release);
                    state.ended_sessions.fetch_add(1, Ordering::AcqRel);
                }
                let _ = ws_write_text(
                    &mut stream,
                    &json!({"type": "success", "id": id, "result": {}}).to_string(),
                );
                break;
            }
            "browsingContext.getTree" => json!({
                "type": "success",
                "id": id,
                "result": {
                    "contexts": [{
                        "context": "CTX-1",
                        "url": "http://127.0.0.1:9999/mock-page",
                        "children": []
                    }]
                }
            }),
            "session.subscribe" => json!({"type": "success", "id": id, "result": {}}),
            "script.addPreloadScript" => json!({
                "type": "success",
                "id": id,
                "result": { "script": "mock-preload-1" }
            }),
            "script.removePreloadScript" => {
                if state.stall_remove_preload.load(Ordering::Acquire) {
                    thread::sleep(Duration::from_secs(10));
                }
                state.removed_preloads.fetch_add(1, Ordering::AcqRel);
                json!({"type": "success", "id": id, "result": {}})
            }
            "script.evaluate" => {
                let expr = req
                    .pointer("/params/expression")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let result_val = if expr.contains("\"operation\":\"list\"") {
                    let bundles = state.applied_bundles.lock().unwrap();
                    let list: Vec<Value> = bundles
                        .iter()
                        .map(|b| json!({"id": b, "nodes": 1, "cleanups": 0}))
                        .collect();
                    json!({"bundles": list})
                } else if expr.contains("\"operation\":\"apply\"") {
                    let mut bundles = state.applied_bundles.lock().unwrap();
                    if !bundles.iter().any(|b| b == "mock.sig") {
                        bundles.push("mock.sig".into());
                    }
                    json!({"status": "applied"})
                } else {
                    json!({"status": "ok"})
                };
                let encoded = format!("1:{}", serde_json::to_string(&result_val).unwrap());
                json!({
                    "type": "success",
                    "id": id,
                    "result": {
                        "type": "success",
                        "realm": "realm-1",
                        "result": { "type": "string", "value": encoded }
                    }
                })
            }
            _ => json!({"type": "success", "id": id, "result": {}}),
        };
        if ws_write_text(&mut stream, &reply.to_string()).is_err() {
            break;
        }
    }
    // Deliberately do NOT auto-release `active_sessions` on abrupt TCP close without `session.end`
    // so we faithfully model Firefox's slot-leak behavior when `Drop` fails to send `session.end`!
}

fn ws_handshake(stream: &mut TcpStream) -> bool {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        let Ok(n) = stream.read(&mut tmp) else {
            return false;
        };
        if n == 0 {
            return false;
        }
        buf.extend_from_slice(&tmp[..n]);
        if buf.len() > 16384 {
            return false;
        }
    }
    let header_str = String::from_utf8_lossy(&buf);
    let key = header_str
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            k.trim()
                .eq_ignore_ascii_case("sec-websocket-key")
                .then(|| v.trim().to_owned())
        })
        .unwrap_or_default();
    if key.is_empty() {
        return false;
    }
    let accept = base64_encode(&sha1(
        format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes(),
    ));
    let resp = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    stream.write_all(resp.as_bytes()).is_ok()
}

fn ws_read_text(stream: &mut TcpStream) -> Option<String> {
    let mut head = [0u8; 2];
    stream.read_exact(&mut head).ok()?;
    let opcode = head[0] & 0x0f;
    let masked = (head[1] & 0x80) != 0;
    let mut len = (head[1] & 0x7f) as usize;
    if len == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext).ok()?;
        len = u16::from_be_bytes(ext) as usize;
    } else if len == 127 {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext).ok()?;
        len = u64::from_be_bytes(ext) as usize;
    }
    let mut mask = [0u8; 4];
    if masked {
        stream.read_exact(&mut mask).ok()?;
    }
    let mut payload = vec![0u8; len];
    stream.read_exact(&mut payload).ok()?;
    if masked {
        for (i, b) in payload.iter_mut().enumerate() {
            *b ^= mask[i % 4];
        }
    }
    if opcode == 0x8 {
        return None;
    }
    String::from_utf8(payload).ok()
}

fn ws_write_text(stream: &mut TcpStream, text: &str) -> std::io::Result<()> {
    let bytes = text.as_bytes();
    let mut frame = Vec::with_capacity(bytes.len() + 10);
    frame.push(0x81);
    if bytes.len() < 126 {
        frame.push(bytes.len() as u8);
    } else if bytes.len() <= u16::MAX as usize {
        frame.push(126);
        frame.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
    } else {
        frame.push(127);
        frame.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    }
    frame.extend_from_slice(bytes);
    stream.write_all(&frame)?;
    stream.flush()
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn temp_fixture(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("injectra-sig-{tag}-{nonce}"));
    let cache_dir = root.join("cache");
    let bundle_dir = root.join("bundle");
    fs::create_dir_all(&cache_dir).unwrap();
    fs::create_dir_all(&bundle_dir).unwrap();
    fs::write(bundle_dir.join("main.js"), "window.__mock_sig = true;").unwrap();
    let manifest = bundle_dir.join("manifest.json");
    fs::write(
        &manifest,
        json!({"version": 1, "id": "mock.sig", "js": "main.js"}).to_string(),
    )
    .unwrap();
    (root, cache_dir, manifest)
}

fn resolve_target_id(port: u16, cache_dir: &PathBuf) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_injectra"))
        .args([
            "--machine",
            "targets",
            "--backend",
            "gecko-bidi",
            "--port",
            &port.to_string(),
        ])
        .env("INJECTRA_CACHE_DIR", cache_dir)
        .output()
        .expect("run targets");
    assert!(
        out.status.success(),
        "targets failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: Value = serde_json::from_slice(&out.stdout).expect("parse targets json");
    parsed["data"][0]["id"]
        .as_str()
        .expect("target id")
        .to_owned()
}

#[cfg(unix)]
#[test]
fn unix_sigterm_releases_gecko_bidi_slot_and_dev_lock() {
    let server = MockBidiServer::start(false);
    let (root, cache_dir, manifest) = temp_fixture("dev-sigterm");
    let target_id = resolve_target_id(server.port, &cache_dir);
    assert_eq!(server.state.ended_sessions.load(Ordering::Acquire), 1);

    let mut child = Command::new(env!("CARGO_BIN_EXE_injectra"))
        .args([
            "--machine",
            "dev",
            "--backend",
            "gecko-bidi",
            "--port",
            &server.port.to_string(),
            "--target",
            &target_id,
            "--bundle",
            manifest.to_str().unwrap(),
        ])
        .env("INJECTRA_CACHE_DIR", &cache_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn dev");

    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);
    let mut state_dir = None::<PathBuf>;
    let mut saw_execution = false;
    let mut lines = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        let mut line = String::new();
        let n = reader.read_line(&mut line).unwrap();
        if n == 0 {
            break;
        }
        if let Ok(v) = serde_json::from_str::<Value>(&line) {
            if v.get("event").and_then(Value::as_str) == Some("dev-ready") {
                state_dir = v
                    .get("state_dir")
                    .and_then(Value::as_str)
                    .map(PathBuf::from);
            }
            if v.get("event").and_then(Value::as_str) == Some("execution") {
                saw_execution = true;
                break;
            }
        }
        lines.push(line);
    }
    assert!(saw_execution, "dev never emitted execution: {lines:?}");
    assert_eq!(server.state.active_sessions.load(Ordering::Acquire), 1);

    let t0 = Instant::now();
    unsafe {
        libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
    }
    let status = child.wait().expect("wait dev");
    let elapsed = t0.elapsed();
    let mut tail = String::new();
    let _ = reader.read_to_string(&mut tail);

    assert!(
        status.success(),
        "dev must exit 0 on SIGTERM (got {status:?}, tail={tail})"
    );
    assert!(
        elapsed < Duration::from_secs(3),
        "SIGTERM teardown took too long: {elapsed:?}"
    );
    assert!(
        tail.contains("dev-stopped"),
        "expected dev-stopped in stdout tail: {tail}"
    );
    assert_eq!(
        server.state.active_sessions.load(Ordering::Acquire),
        0,
        "BiDi session slot must be released on SIGTERM"
    );
    assert_eq!(server.state.ended_sessions.load(Ordering::Acquire), 2);

    // Confirm `dev.lock` is released immediately.
    if let Some(dir) = state_dir {
        let lock_file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(dir.join("dev.lock"))
            .expect("open dev.lock");
        lock_file
            .try_lock_exclusive()
            .expect("dev.lock must be unlocked after SIGTERM");
    }

    // Confirm next CLI call immediately acquires the BiDi slot.
    let list_out = Command::new(env!("CARGO_BIN_EXE_injectra"))
        .args([
            "--machine",
            "list",
            "--backend",
            "gecko-bidi",
            "--port",
            &server.port.to_string(),
            "--target",
            &target_id,
        ])
        .env("INJECTRA_CACHE_DIR", &cache_dir)
        .output()
        .expect("run post-dev list");
    assert!(list_out.status.success());

    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn unix_sigterm_on_preload_tolerates_eintr_and_releases_bidi_slot() {
    let server = MockBidiServer::start(false);
    let (root, cache_dir, manifest) = temp_fixture("preload-sigterm");
    let target_id = resolve_target_id(server.port, &cache_dir);
    let ready_file = root.join("preload-ready.json");

    let child = Command::new(env!("CARGO_BIN_EXE_injectra"))
        .args([
            "--machine",
            "preload",
            "--backend",
            "gecko-bidi",
            "--port",
            &server.port.to_string(),
            "--target",
            &target_id,
            "--bundle",
            manifest.to_str().unwrap(),
            "--ready-file",
            ready_file.to_str().unwrap(),
        ])
        .env("INJECTRA_CACHE_DIR", &cache_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn preload");

    let deadline = Instant::now() + Duration::from_secs(8);
    while !ready_file.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(ready_file.exists(), "preload ready_file was not written");

    let t0 = Instant::now();
    unsafe {
        libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
    }
    let output = child.wait_with_output().expect("wait preload");
    let elapsed = t0.elapsed();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "preload must exit 0 on SIGTERM (EINTR regression): status={:?} stdout={stdout} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(elapsed < Duration::from_secs(3));
    let parsed: Value = serde_json::from_str(stdout.trim()).expect("parse machine receipt");
    assert_eq!(parsed["ok"], json!(true));
    assert_eq!(parsed["data"]["removed_preload"], json!(true));
    assert_eq!(server.state.removed_preloads.load(Ordering::Acquire), 1);
    assert_eq!(server.state.active_sessions.load(Ordering::Acquire), 0);

    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn unix_second_sigterm_forces_immediate_exit_when_teardown_stalls() {
    let server = MockBidiServer::start(true);
    let (root, cache_dir, manifest) = temp_fixture("preload-double-sigterm");
    let target_id = resolve_target_id(server.port, &cache_dir);
    let ready_file = root.join("preload-ready.json");

    let mut child = Command::new(env!("CARGO_BIN_EXE_injectra"))
        .args([
            "--machine",
            "preload",
            "--backend",
            "gecko-bidi",
            "--port",
            &server.port.to_string(),
            "--target",
            &target_id,
            "--bundle",
            manifest.to_str().unwrap(),
            "--ready-file",
            ready_file.to_str().unwrap(),
        ])
        .env("INJECTRA_CACHE_DIR", &cache_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn preload");

    let deadline = Instant::now() + Duration::from_secs(8);
    while !ready_file.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(ready_file.exists());

    let t0 = Instant::now();
    unsafe {
        libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
    }
    thread::sleep(Duration::from_millis(250));
    unsafe {
        libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
    }
    let status = child.wait().expect("wait double-sigterm");
    let elapsed = t0.elapsed();
    assert_eq!(status.code(), Some(143));
    assert!(
        elapsed < Duration::from_secs(2),
        "2nd SIGTERM must force-exit promptly instead of stalling 10s (took {elapsed:?})"
    );

    let _ = fs::remove_dir_all(&root);
}

#[cfg(windows)]
#[test]
fn windows_ctrl_break_releases_gecko_bidi_slot_when_console_attached() {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CTRL_BREAK_EVENT: u32 = 1;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GenerateConsoleCtrlEvent(dw_ctrl_event: u32, dw_process_group_id: u32) -> i32;
    }

    let server = MockBidiServer::start(false);
    let (root, cache_dir, manifest) = temp_fixture("win-ctrl-break");
    let target_id = resolve_target_id(server.port, &cache_dir);

    let mut child = Command::new(env!("CARGO_BIN_EXE_injectra"))
        .args([
            "--machine",
            "dev",
            "--backend",
            "gecko-bidi",
            "--port",
            &server.port.to_string(),
            "--target",
            &target_id,
            "--bundle",
            manifest.to_str().unwrap(),
        ])
        .env("INJECTRA_CACHE_DIR", &cache_dir)
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn dev");

    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);
    let mut state_dir: Option<PathBuf> = None;
    let mut saw_execution = false;
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let mut line = String::new();
        let n = reader.read_line(&mut line).unwrap();
        if n == 0 {
            break;
        }
        if let Ok(v) = serde_json::from_str::<Value>(&line) {
            if v.get("event").and_then(Value::as_str) == Some("dev-started") {
                state_dir = v
                    .get("state_dir")
                    .and_then(Value::as_str)
                    .map(PathBuf::from);
            }
            if v.get("event").and_then(Value::as_str) == Some("execution") {
                saw_execution = true;
                break;
            }
        }
    }
    assert!(saw_execution, "dev never emitted execution on Windows");

    let sent = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) };
    if sent == 0 {
        // Console-less runner (e.g. Session 0 / detached SSH without attached console):
        // clean up and exit explicitly without falsely claiming CTRL_BREAK delivery.
        let _ = child.kill();
        let _ = child.wait();
        let _ = fs::remove_dir_all(&root);
        return;
    }

    let status = child.wait().expect("wait dev");
    assert!(status.success(), "dev must exit 0 on CTRL_BREAK_EVENT");
    assert_eq!(server.state.active_sessions.load(Ordering::Acquire), 0);
    assert_eq!(server.state.ended_sessions.load(Ordering::Acquire), 2);
    if let Some(dir) = state_dir {
        let lock_file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(dir.join("dev.lock"))
            .expect("open dev.lock");
        lock_file
            .try_lock_exclusive()
            .expect("dev.lock must be unlocked after CTRL_BREAK_EVENT");
    }
    let _ = fs::remove_dir_all(&root);
}
