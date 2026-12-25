use super::*;
use injectra_web::LifecycleEvent;
use std::net::Ipv4Addr;
use tungstenite::Message;

fn reply_from_server(reply: Value) -> Result<Value> {
    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        let mut socket = tungstenite::accept(stream).unwrap();
        let command: Value =
            serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(command["method"], "Runtime.evaluate");
        socket
            .send(Message::Text(
                json!({"method":"Runtime.consoleAPICalled","params":{}})
                    .to_string()
                    .into(),
            ))
            .unwrap();
        socket
            .send(Message::Text(
                json!({"id":999,"result":{}}).to_string().into(),
            ))
            .unwrap();
        let mut reply = reply;
        reply["id"] = command["id"].clone();
        socket
            .send(Message::Text(reply.to_string().into()))
            .unwrap();
    });
    let result = CdpSession::connect(
        &format!("ws://127.0.0.1:{port}/devtools/page/test"),
        port,
        TargetRef::new(&injectra_core::BackendId::fresh(), "test"),
    )?
    .evaluate_page("1");
    server.join().unwrap();
    result
}

#[test]
fn correlates_replies_and_reports_protocol_and_script_errors() {
    assert_eq!(
        reply_from_server(json!({"result":{"result":{"value":1}}})).unwrap(),
        json!(1)
    );
    assert_eq!(
        reply_from_server(json!({"result":{"result":{"type":"undefined"}}})).unwrap(),
        Value::Null
    );
    assert!(
        reply_from_server(json!({"error":{"message":"unsupported"}}))
            .unwrap_err()
            .to_string()
            .contains("CDP error")
    );
    assert!(
        reply_from_server(json!({"result":{"exceptionDetails":{"text":"script failure"}}}))
            .unwrap_err()
            .to_string()
            .contains("JavaScript failed")
    );
}
#[test]
fn discovery_cannot_redirect_execution_off_endpoint() {
    for value in [
        "ws://evil.test:9222/devtools/page/1",
        "ws://127.0.0.1:9223/devtools/page/1",
        "ws://user@127.0.0.1:9222/devtools/page/1",
        "ws://127.0.0.1:9222/devtools/browser/1",
        "wss://127.0.0.1:9222/devtools/page/1",
    ] {
        assert!(validate_socket(value, 9222).is_err(), "{value}");
    }
    assert!(validate_socket("ws://127.0.0.1:9222/devtools/page/abc", 9222).is_ok());
    assert!(validate_socket("ws://127.0.0.1:9222/devtools/iframe/def", 9222).is_ok());
}

#[test]
fn subframe_session_resolves_default_main_world_context_and_rejects_missing_frame() {
    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        let mut socket = tungstenite::accept(stream).unwrap();
        loop {
            let Ok(msg) = socket.read() else { break };
            if msg.is_close() {
                break;
            }
            let Ok(text) = msg.to_text() else { continue };
            let cmd: Value = serde_json::from_str(text).unwrap();
            let id = cmd["id"].clone();
            match cmd["method"].as_str().unwrap_or("") {
                "Page.getFrameTree" => {
                    socket
                        .send(Message::Text(
                            json!({
                                "id": id,
                                "result": {
                                    "frameTree": {
                                        "frame": { "id": "MAIN", "url": "https://main.test" },
                                        "childFrames": [
                                            { "frame": { "id": "SUB1", "url": "https://main.test/sub", "name": "inner" } }
                                        ]
                                    }
                                }
                            })
                            .to_string()
                            .into(),
                        ))
                        .unwrap();
                }
                "DOM.getDocument" => {
                    socket
                        .send(Message::Text(
                            json!({ "id": id, "result": {} }).to_string().into(),
                        ))
                        .unwrap();
                }
                "Runtime.enable" => {
                    socket
                        .send(Message::Text(
                            json!({
                                "method": "Runtime.executionContextCreated",
                                "params": {
                                    "context": {
                                        "id": 11,
                                        "auxData": { "frameId": "MAIN", "isDefault": true }
                                    }
                                }
                            })
                            .to_string()
                            .into(),
                        ))
                        .unwrap();
                    socket
                        .send(Message::Text(
                            json!({
                                "method": "Runtime.executionContextCreated",
                                "params": {
                                    "context": {
                                        "id": 22,
                                        "auxData": { "frameId": "SUB1", "isDefault": false }
                                    }
                                }
                            })
                            .to_string()
                            .into(),
                        ))
                        .unwrap();
                    socket
                        .send(Message::Text(
                            json!({
                                "method": "Runtime.executionContextCreated",
                                "params": {
                                    "context": {
                                        "id": 33,
                                        "auxData": { "frameId": "SUB1", "isDefault": true }
                                    }
                                }
                            })
                            .to_string()
                            .into(),
                        ))
                        .unwrap();
                    socket
                        .send(Message::Text(
                            json!({ "id": id, "result": {} }).to_string().into(),
                        ))
                        .unwrap();
                }
                "Runtime.evaluate" => {
                    assert_eq!(cmd["params"]["contextId"], json!(33));
                    socket
                        .send(Message::Text(
                            json!({ "id": id, "result": { "result": { "value": "subframe-ok" } } })
                                .to_string()
                                .into(),
                        ))
                        .unwrap();
                }
                _ => {}
            }
        }
    });

    let ws_url = format!("ws://127.0.0.1:{port}/devtools/page/MAIN");
    let mut sess = CdpSession::connect_with_frame(
        &ws_url,
        port,
        TargetRef::new(&injectra_core::BackendId::fresh(), "MAIN#frame:SUB1"),
        Some("SUB1".into()),
    )
    .unwrap();
    assert_eq!(sess.evaluate_page("'probe'").unwrap(), json!("subframe-ok"));

    sess.frame_id = Some("GONE".into());
    let err = sess.evaluate_page("'probe'").unwrap_err();
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::TargetNotFound, Certainty::NotExecuted)
    );
    drop(sess);
    server.join().unwrap();
}

mod failure_contract {
    use super::*;
    use std::net::Ipv4Addr;
    use std::net::TcpListener;
    use tungstenite::Message;
    fn exchange(reply: Option<Value>) -> Error {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(TIMEOUT)).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            let request: Value =
                serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
            if let Some(mut reply) = reply {
                reply["id"] = request["id"].clone();
                socket
                    .send(Message::Text(reply.to_string().into()))
                    .unwrap();
            } else {
                socket.close(None).unwrap();
            }
        });
        let target = TargetRef::new(&injectra_core::BackendId::fresh(), "test");
        let result = CdpSession::connect(
            &format!("ws://127.0.0.1:{port}/devtools/page/test"),
            port,
            target,
        )
        .unwrap()
        .evaluate_page("effect()");
        server.join().unwrap();
        result.unwrap_err()
    }
    #[test]
    fn classifies_script_results_protocol_errors_and_lost_replies() {
        let script = exchange(Some(
            json!({"result":{"exceptionDetails":{"text":"bad script"}}}),
        ));
        assert_eq!(
            (script.kind, script.certainty),
            (ErrorKind::Execution, Certainty::Executed)
        );
        let encoding = exchange(Some(
            json!({"result":{"result":{"type":"object","description":"Window"}}}),
        ));
        assert_eq!(
            (encoding.kind, encoding.certainty),
            (ErrorKind::ResultEncoding, Certainty::Executed)
        );
        let protocol = exchange(Some(
            json!({"error":{"message":"execution may have timed out"}}),
        ));
        assert_eq!(protocol.certainty, Certainty::Unknown);
        let lost = exchange(None);
        assert_eq!(
            (lost.kind, lost.certainty),
            (ErrorKind::Connection, Certainty::Unknown)
        );
        let invalid = validate_socket("ws://example.test/devtools/page/x", 9222).unwrap_err();
        assert_eq!(invalid.certainty, Certainty::NotExecuted);
    }
}

#[test]
fn preload_installs_auto_attach_handles_children_and_maps_disconnect_to_unknown() {
    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let child_resumed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let child_resumed_flag = child_resumed.clone();

    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        let mut socket = tungstenite::accept(stream).unwrap();
        let mut child_attached_sent = false;
        loop {
            let Ok(msg) = socket.read() else { break };
            if msg.is_close() {
                break;
            }
            let Ok(text) = msg.to_text() else { continue };
            let cmd: Value = serde_json::from_str(text).unwrap();
            let id = cmd["id"].clone();
            let sid = cmd.get("sessionId").and_then(Value::as_str);
            match (sid, cmd["method"].as_str().unwrap_or("")) {
                (None, "Page.enable") => {
                    socket
                        .send(Message::Text(
                            json!({"id": id, "result": {}}).to_string().into(),
                        ))
                        .unwrap();
                }
                (None, "Page.addScriptToEvaluateOnNewDocument") => {
                    socket
                        .send(Message::Text(
                            json!({"id": id, "result": {"identifier": "top-script-1"}})
                                .to_string()
                                .into(),
                        ))
                        .unwrap();
                }
                (None, "Target.setAutoAttach") => {
                    assert_eq!(cmd["params"]["flatten"], json!(true));
                    socket
                        .send(Message::Text(
                            json!({"id": id, "result": {}}).to_string().into(),
                        ))
                        .unwrap();
                    if !child_attached_sent {
                        child_attached_sent = true;
                        socket
                            .send(Message::Text(
                                json!({
                                    "method": "Target.attachedToTarget",
                                    "params": {
                                        "sessionId": "child-sess-1",
                                        "targetInfo": { "targetId": "CHILD-1", "url": "https://sub.test/" },
                                        "waitingForDebugger": true
                                    }
                                })
                                .to_string()
                                .into(),
                            ))
                            .unwrap();
                    }
                }
                (Some("child-sess-1"), "Page.enable") => {
                    socket
                        .send(Message::Text(
                            json!({"id": id, "sessionId": "child-sess-1", "result": {}})
                                .to_string()
                                .into(),
                        ))
                        .unwrap();
                }
                (Some("child-sess-1"), "Page.addScriptToEvaluateOnNewDocument") => {
                    socket
                        .send(Message::Text(
                            json!({
                                "id": id,
                                "sessionId": "child-sess-1",
                                "result": {"identifier": "child-script-1"}
                            })
                            .to_string()
                            .into(),
                        ))
                        .unwrap();
                }
                (Some("child-sess-1"), "Runtime.runIfWaitingForDebugger") => {
                    child_resumed_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                    socket
                        .send(Message::Text(
                            json!({"id": id, "sessionId": "child-sess-1", "result": {}})
                                .to_string()
                                .into(),
                        ))
                        .unwrap();
                    socket
                        .send(Message::Text(
                            json!({
                                "method": "Page.frameNavigated",
                                "params": { "frame": { "id": "MAIN", "url": "https://app.test/next" } }
                            })
                            .to_string()
                            .into(),
                        ))
                        .unwrap();
                }
                (None, "Page.removeScriptToEvaluateOnNewDocument") => {
                    assert_eq!(cmd["params"]["identifier"], json!("top-script-1"));
                    socket
                        .send(Message::Text(
                            json!({"id": id, "result": {}}).to_string().into(),
                        ))
                        .unwrap();
                }
                (Some("child-sess-1"), "Page.removeScriptToEvaluateOnNewDocument") => {
                    assert_eq!(cmd["params"]["identifier"], json!("child-script-1"));
                    socket
                        .send(Message::Text(
                            json!({"id": id, "sessionId": "child-sess-1", "result": {}})
                                .to_string()
                                .into(),
                        ))
                        .unwrap();
                    let _ = socket.close(None);
                    break;
                }
                _ => {}
            }
        }
    });

    let ws_url = format!("ws://127.0.0.1:{port}/devtools/page/MAIN");
    let mut sess = CdpSession::connect(
        &ws_url,
        port,
        TargetRef::new(&injectra_core::BackendId::fresh(), "MAIN"),
    )
    .unwrap();
    assert!(sess.capabilities().contains(&PAGE_PRELOAD));

    let reg = sess.add_preload_script("globalThis.__p=1;").unwrap();
    assert_eq!(reg.script_id, "top-script-1");

    let mut seen_child = false;
    let mut seen_nav = false;
    for _ in 0..4 {
        for ev in sess.poll_lifecycle(Duration::from_millis(100)).unwrap() {
            match ev {
                LifecycleEvent::ChildAttached {
                    session_id,
                    preload_installed,
                    ..
                } => {
                    assert_eq!(session_id, "child-sess-1");
                    assert!(preload_installed);
                    seen_child = true;
                }
                LifecycleEvent::Navigated { url, .. } => {
                    assert_eq!(url, "https://app.test/next");
                    seen_nav = true;
                }
                LifecycleEvent::TargetDestroyed { .. } => {}
            }
        }
        if seen_child && seen_nav {
            break;
        }
    }
    assert!(seen_child && seen_nav);
    assert!(child_resumed.load(std::sync::atomic::Ordering::Relaxed));

    sess.remove_preload_script(&reg.script_id).unwrap();
    let disconnect_err = sess.poll_lifecycle(Duration::from_millis(100)).unwrap_err();
    assert_eq!(
        (disconnect_err.kind, disconnect_err.certainty),
        (ErrorKind::Connection, Certainty::Unknown)
    );
    drop(sess);
    server.join().unwrap();
}

#[test]
fn transport_error_preserves_source_cause_chain() {
    let err = injectra_ws_rpc::transport_error(
        tungstenite::Error::ConnectionClosed,
        Phase::Execute,
        Certainty::Unknown,
    );
    assert_eq!(
        (err.kind, err.phase, err.certainty),
        (ErrorKind::Connection, Phase::Execute, Certainty::Unknown)
    );
    assert!(std::error::Error::source(&err).is_some());
}
