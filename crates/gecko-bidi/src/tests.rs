use super::identity::{resolve_bidi_context, top_level_public_id};
use super::session::BidiConnection;
use super::*;
use injectra_web::{LifecycleEvent, PAGE_PRELOAD};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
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
    // Drop backend to flush the pooled BiDi connection via session.end.
    drop(backend);
    // Two poisoned eval failures + final pooled backend drop = 3 clean session.end calls.
    assert_eq!(session_ended_count.load(Ordering::Relaxed), 3);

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
    let preload = sess.as_preload().unwrap();
    let reg = preload.add_preload_script("1").unwrap();
    assert_eq!(reg.script_id, "bidi-pre-1");
    let events = preload.poll_lifecycle(Duration::from_millis(100)).unwrap();
    assert_eq!(
        events,
        vec![LifecycleEvent::Navigated {
            target_id: "CTX-TOP".into(),
            url: "https://example.test/".into(),
        }]
    );
    preload.remove_preload_script(&reg.script_id).unwrap();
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

#[test]
fn lazy_title_resolution_skips_privileged_caps_at_eight_and_fails_open() {
    use injectra_web::WEB_TARGETS_FRAMES;
    use std::sync::Mutex;

    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let evaluated_contexts = Arc::new(Mutex::new(Vec::<String>::new()));
    let eval_log = Arc::clone(&evaluated_contexts);
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_server = Arc::clone(&stop_flag);

    let mut contexts = vec![
        json!({"context": "CTX-ABOUT", "url": "about:home", "children": []}),
        json!({"context": "CTX-CHROME", "url": "chrome://browser/content/browser.xhtml", "children": []}),
    ];
    for i in 0..10 {
        contexts.push(json!({
            "context": format!("CTX-P{i}"),
            "url": format!("http://127.0.0.1/p{i}"),
            "children": []
        }));
    }
    let contexts_val = Value::Array(contexts);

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
                        let _ = ws.send(Message::Text(
                            json!({"type":"success","id":id,"result":{"sessionId":"s-title","capabilities":{}}})
                                .to_string()
                                .into(),
                        ));
                    }
                    "session.end" => {
                        let _ = ws.send(Message::Text(
                            json!({"type":"success","id":id,"result":{}})
                                .to_string()
                                .into(),
                        ));
                        break;
                    }
                    "browsingContext.getTree" => {
                        let _ = ws.send(Message::Text(
                            json!({"type":"success","id":id,"result":{"contexts": contexts_val}})
                                .to_string()
                                .into(),
                        ));
                    }
                    "script.evaluate" => {
                        let ctx = req["params"]["target"]["context"]
                            .as_str()
                            .unwrap_or("")
                            .to_owned();
                        eval_log.lock().unwrap().push(ctx.clone());
                        let reply = if ctx == "CTX-P1" {
                            json!({"type":"error","id":id,"error":"unsupported operation","message":"System access is required"})
                        } else if ctx == "CTX-P2" {
                            json!({"type":"error","id":id,"error":"no such frame","message":"gone"})
                        } else {
                            json!({
                                "type": "success",
                                "id": id,
                                "result": {
                                    "type": "success",
                                    "result": { "type": "string", "value": format!("Title for {ctx}") }
                                }
                            })
                        };
                        let _ = ws.send(Message::Text(reply.to_string().into()));
                    }
                    _ => {}
                }
            }
        }
    });

    let backend = GeckoBidiBackend::new(port).unwrap();
    assert_eq!(backend.discovery_capabilities(), &[WEB_TARGETS_FRAMES]);

    // Default targets() must NEVER run script.evaluate.
    let mut targets = backend.targets().unwrap();
    assert_eq!(targets.len(), 12);
    assert!(evaluated_contexts.lock().unwrap().is_empty());
    assert_eq!(targets[2].title, "http://127.0.0.1/p0");

    // Lazy resolve_target_titles skips privileged URLs, caps at 8, and fails open per target.
    backend.resolve_target_titles(&mut targets).unwrap();
    let probed = evaluated_contexts.lock().unwrap().clone();
    assert_eq!(probed.len(), 8);
    assert!(!probed.iter().any(|c| c == "CTX-ABOUT" || c == "CTX-CHROME"));
    assert_eq!(targets[0].title, "about:home");
    assert_eq!(targets[1].title, "chrome://browser/content/browser.xhtml");
    assert_eq!(targets[2].title, "Title for CTX-P0");
    assert_eq!(targets[3].title, "http://127.0.0.1/p1"); // PolicyBlocked fail-open
    assert_eq!(targets[4].title, "http://127.0.0.1/p2"); // no such frame fail-open
    assert_eq!(targets[9].title, "Title for CTX-P7"); // 8th probed normal context
    assert_eq!(targets[10].title, "http://127.0.0.1/p8"); // beyond cap=8
    assert_eq!(targets[11].title, "http://127.0.0.1/p9");

    drop(backend);
    stop_flag.store(true, Ordering::Relaxed);
    let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, port));
    server.join().unwrap();
}

#[test]
fn bidi_pools_single_session_across_happy_path_and_excludes_preload() {
    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let new_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let end_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let stop_flag = Arc::new(AtomicBool::new(false));
    let n_srv = Arc::clone(&new_count);
    let e_srv = Arc::clone(&end_count);
    let s_srv = Arc::clone(&stop_flag);

    let server = std::thread::spawn(move || {
        while !s_srv.load(Ordering::Relaxed) {
            let Ok((stream, _)) = listener.accept() else {
                break;
            };
            if s_srv.load(Ordering::Relaxed) {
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
                        n_srv.fetch_add(1, Ordering::Relaxed);
                        let _ = ws.send(Message::Text(
                            json!({"type":"success","id":id,"result":{"sessionId":"s-pool","capabilities":{}}})
                                .to_string()
                                .into(),
                        ));
                    }
                    "session.end" => {
                        e_srv.fetch_add(1, Ordering::Relaxed);
                        let _ = ws.send(Message::Text(
                            json!({"type":"success","id":id,"result":{}})
                                .to_string()
                                .into(),
                        ));
                        break;
                    }
                    "browsingContext.getTree" => {
                        let _ = ws.send(Message::Text(
                            json!({
                                "type": "success",
                                "id": id,
                                "result": {
                                    "contexts": [{ "context": "CTX-1", "url": "http://127.0.0.1/app", "children": [] }]
                                }
                            })
                            .to_string()
                            .into(),
                        ));
                    }
                    "script.evaluate" => {
                        let expr = req["params"]["expression"].as_str().unwrap_or("");
                        let value = if expr.contains("document.title")
                            && !expr.contains("__injectraBiDi")
                        {
                            "Pooled Title"
                        } else {
                            "1:\"ok\""
                        };
                        let _ = ws.send(Message::Text(
                            json!({
                                "type": "success",
                                "id": id,
                                "result": { "type": "success", "result": { "type": "string", "value": value } }
                            })
                            .to_string()
                            .into(),
                        ));
                    }
                    "script.addPreloadScript" => {
                        let _ = ws.send(Message::Text(
                            json!({"type":"success","id":id,"result":{"script":"pre-1"}})
                                .to_string()
                                .into(),
                        ));
                    }
                    "session.subscribe" => {
                        let _ = ws.send(Message::Text(
                            json!({"type":"success","id":id,"result":{}})
                                .to_string()
                                .into(),
                        ));
                    }
                    _ => {}
                }
            }
        }
    });

    // 1. Multi-step happy path reuses ONE session.new until backend drop.
    {
        let backend = GeckoBidiBackend::new(port).unwrap();
        let mut t = backend.targets().unwrap();
        backend.resolve_target_titles(&mut t).unwrap();
        assert_eq!(t[0].title, "Pooled Title");
        assert_eq!(
            injectra_application::eval(&backend, &t[0].reference, "'a'").unwrap(),
            json!("ok")
        );
        assert_eq!(
            injectra_application::eval(&backend, &t[0].reference, "'b'").unwrap(),
            json!("ok")
        );
        assert_eq!(backend.targets_with_frames().unwrap().len(), 1);
        assert_eq!(new_count.load(Ordering::Relaxed), 1);
        assert_eq!(end_count.load(Ordering::Relaxed), 0);
    }
    assert_eq!(new_count.load(Ordering::Relaxed), 1);
    assert_eq!(end_count.load(Ordering::Relaxed), 1);

    // 2. Preload session is NEVER returned to the pool; drops immediately with session.end.
    {
        let backend = GeckoBidiBackend::new(port).unwrap();
        let t = backend.targets().unwrap();
        {
            let mut sess = backend.connect(&t[0].reference).unwrap();
            sess.as_preload().unwrap().add_preload_script("1").unwrap();
        }
        // Preload drop already ended session #2 before backend dropped.
        assert_eq!(new_count.load(Ordering::Relaxed), 2);
        assert_eq!(end_count.load(Ordering::Relaxed), 2);
    }
    assert_eq!(new_count.load(Ordering::Relaxed), 2);
    assert_eq!(end_count.load(Ordering::Relaxed), 2);

    stop_flag.store(true, Ordering::Relaxed);
    let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, port));
    server.join().unwrap();
}
