use injectra_bootstrap::*;
use injectra_core::Certainty;
use std::{sync::Arc, thread, time::Duration};
fn connected() -> (Arc<Broker>, String, Page) {
    let b = Arc::new(Broker::new());
    let key = random_token();
    b.register_artifact("fixture", &key).unwrap();
    let hello = Hello {
        artifact: "fixture".into(),
        instance: random_token(),
        pid: 42,
        client_nonce: random_token(),
    };
    let c = b.challenge(hello.clone()).unwrap();
    assert_eq!(
        c.server_proof,
        proof(
            &key,
            "server",
            &hello.artifact,
            &hello.instance,
            hello.pid,
            &hello.client_nonce,
            &c.server_nonce
        )
        .unwrap()
    );
    let r = b
        .authenticate(Register {
            challenge_id: c.challenge_id,
            client_proof: proof(
                &key,
                "client",
                &hello.artifact,
                &hello.instance,
                hello.pid,
                &hello.client_nonce,
                &c.server_nonce,
            )
            .unwrap(),
        })
        .unwrap();
    let p = Page {
        id: "1".into(),
        generation: "document1".into(),
        title: "fixture".into(),
        url: "file:///fixture.html".into(),
        ..Page::default()
    };
    b.report(
        &r.session,
        Report {
            pages: vec![p.clone()],
            receipts: vec![],
            logs: vec![],
        },
    )
    .unwrap();
    (b, r.session, p)
}
fn receive(b: &Broker, s: &str) -> Command {
    for _ in 0..100 {
        if let Some(c) = b.poll(s).unwrap() {
            return c;
        }
        thread::sleep(Duration::from_millis(2));
    }
    panic!("No command");
}
fn ack(c: &Command) -> Receipt {
    Receipt {
        request_id: c.request_id.clone(),
        page: c.page.clone(),
        generation: c.generation.clone(),
        revision: c.revision.clone(),
        ok: true,
        value: serde_json::json!(7),
        error: None,
        certainty: "Executed".into(),
    }
}
#[test]
fn role_and_replay_are_rejected() {
    let b = Broker::new();
    let key = random_token();
    b.register_artifact("fixture", &key).unwrap();
    let h = Hello {
        artifact: "fixture".into(),
        instance: random_token(),
        pid: 1,
        client_nonce: random_token(),
    };
    let c = b.challenge(h).unwrap();
    let r = Register {
        challenge_id: c.challenge_id,
        client_proof: c.server_proof,
    };
    assert!(b.authenticate(r.clone()).is_err());
    assert!(b.authenticate(r).is_err());
}
#[test]
fn targets_ack_independently_and_old_generations_cannot_execute() {
    let (b, s, p) = connected();
    let p2 = Page {
        id: "2".into(),
        ..p.clone()
    };
    b.report(
        &s,
        Report {
            pages: vec![p.clone(), p2.clone()],
            receipts: vec![],
            logs: vec![],
        },
    )
    .unwrap();
    let t = b.targets().into_iter().find(|t| t.page == "1").unwrap();
    let worker = {
        let b = b.clone();
        let id = t.id.clone();
        thread::spawn(move || b.submit(&id, "v1", "1+6", Duration::from_secs(1)))
    };
    let c = receive(&b, &s);
    b.report(
        &s,
        Report {
            pages: vec![p.clone(), p2.clone()],
            receipts: vec![ack(&c)],
            logs: vec![],
        },
    )
    .unwrap();
    assert_eq!(worker.join().unwrap().unwrap(), 7);
    let targets = b.targets();
    assert_eq!(
        targets
            .iter()
            .find(|t| t.page == "1")
            .unwrap()
            .applied_revision
            .as_deref(),
        Some("v1")
    );
    assert_eq!(
        targets
            .iter()
            .find(|t| t.page == "2")
            .unwrap()
            .applied_revision,
        None
    );
    let new = Page {
        generation: "document2".into(),
        ..p
    };
    b.report(
        &s,
        Report {
            pages: vec![new, p2],
            receipts: vec![],
            logs: vec![],
        },
    )
    .unwrap();
    assert_eq!(
        b.submit(&t.id, "v2", "8", Duration::from_millis(1))
            .unwrap_err()
            .certainty,
        Certainty::NotExecuted
    );
}
#[test]
fn timeout_does_not_redeliver_and_late_receipt_cannot_claim_applied() {
    let (b, s, p) = connected();
    let t = b.targets().remove(0);
    let e = b
        .submit(&t.id, "never-polled", "1", Duration::from_millis(2))
        .unwrap_err();
    assert_eq!(e.certainty, Certainty::NotExecuted);
    assert!(b.poll(&s).unwrap().is_none());
    let worker = {
        let b = b.clone();
        thread::spawn(move || b.submit(&t.id, "uncertain", "2", Duration::from_millis(40)))
    };
    let c = receive(&b, &s);
    assert_eq!(
        worker.join().unwrap().unwrap_err().certainty,
        Certainty::Unknown
    );
    assert!(b.poll(&s).unwrap().is_none());
    b.report(
        &s,
        Report {
            pages: vec![p],
            receipts: vec![ack(&c)],
            logs: vec![],
        },
    )
    .unwrap();
    assert_eq!(b.targets()[0].applied_revision, None);
}
#[test]
fn wrong_revision_is_rejected_without_completing_request() {
    let (b, s, p) = connected();
    let t = b.targets().remove(0);
    let worker = {
        let b = b.clone();
        thread::spawn(move || b.submit(&t.id, "v1", "2", Duration::from_secs(1)))
    };
    let c = receive(&b, &s);
    let mut wrong = ack(&c);
    wrong.revision = "v2".into();
    assert!(
        b.report(
            &s,
            Report {
                pages: vec![p.clone()],
                receipts: vec![wrong],
                logs: vec![],
            }
        )
        .is_err()
    );
    b.report(
        &s,
        Report {
            pages: vec![p],
            receipts: vec![ack(&c)],
            logs: vec![],
        },
    )
    .unwrap();
    assert_eq!(worker.join().unwrap().unwrap(), 7);
}
#[test]
fn disconnect_preserves_delivery_uncertainty() {
    let (b, s, _) = connected();
    let t = b.targets().remove(0);
    let worker = {
        let b = b.clone();
        thread::spawn(move || b.submit(&t.id, "v1", "2", Duration::from_secs(1)))
    };
    receive(&b, &s);
    b.disconnect(&s);
    assert_eq!(
        worker.join().unwrap().unwrap_err().certainty,
        Certainty::Unknown
    );
    assert!(b.targets().is_empty());
}
#[test]
fn node_and_rust_use_the_same_proof_bytes() {
    let key = "11".repeat(32);
    let expected = proof(&key, "server", "fixture", "process", 42, "client", "server").unwrap();
    let script = "const c=require('crypto');process.stdout.write(c.createHmac('sha256',Buffer.from(process.argv[1],'hex')).update(JSON.stringify(['injectra-bootstrap-v1','server','fixture','process',42,'client','server'])).digest('hex'))";
    let out = std::process::Command::new("node")
        .args(["-e", script, &key])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
}

#[test]
fn target_ids_never_disclose_session_bearers() {
    let (b, s, _) = connected();
    let t = b.targets().remove(0);
    assert!(!t.id.contains(&s));
    assert!(b.poll(t.id.split(':').next().unwrap()).is_err());
}
#[test]
fn newer_uncertain_or_executed_failure_clears_old_applied_revision() {
    for certainty in ["Executed", "Unknown", "NotExecuted"] {
        let (b, s, p) = connected();
        let id = b.targets().remove(0).id;
        let worker = {
            let b = b.clone();
            let id = id.clone();
            thread::spawn(move || b.submit(&id, "v1", "1", Duration::from_secs(1)))
        };
        let c = receive(&b, &s);
        b.report(
            &s,
            Report {
                pages: vec![p.clone()],
                receipts: vec![ack(&c)],
                logs: vec![],
            },
        )
        .unwrap();
        worker.join().unwrap().unwrap();
        let worker = {
            let b = b.clone();
            let id = id.clone();
            thread::spawn(move || b.submit(&id, "v2", "2", Duration::from_secs(1)))
        };
        let c = receive(&b, &s);
        let mut r = ack(&c);
        r.ok = false;
        r.error = Some("failure".into());
        r.certainty = certainty.into();
        b.report(
            &s,
            Report {
                pages: vec![p],
                receipts: vec![r],
                logs: vec![],
            },
        )
        .unwrap();
        assert!(worker.join().unwrap().is_err());
        assert_eq!(
            b.targets()[0].applied_revision.as_deref(),
            if certainty == "NotExecuted" {
                Some("v1")
            } else {
                None
            }
        );
    }
}
#[test]
fn old_revision_is_preserved_only_until_a_new_request_is_dispatched() {
    let (b, s, p) = connected();
    let id = b.targets().remove(0).id;
    let worker = {
        let b = b.clone();
        let id = id.clone();
        thread::spawn(move || b.submit(&id, "v1", "1", Duration::from_secs(1)))
    };
    let c = receive(&b, &s);
    b.report(
        &s,
        Report {
            pages: vec![p],
            receipts: vec![ack(&c)],
            logs: vec![],
        },
    )
    .unwrap();
    worker.join().unwrap().unwrap();
    assert_eq!(
        b.submit(&id, "v2", "2", Duration::from_millis(2))
            .unwrap_err()
            .certainty,
        Certainty::NotExecuted
    );
    assert_eq!(b.targets()[0].applied_revision.as_deref(), Some("v1"));
    let worker = {
        let b = b.clone();
        thread::spawn(move || b.submit(&id, "v3", "3", Duration::from_millis(40)))
    };
    receive(&b, &s);
    assert_eq!(
        worker.join().unwrap().unwrap_err().certainty,
        Certainty::Unknown
    );
    assert_eq!(b.targets()[0].applied_revision, None);
}
#[test]
fn late_logs_keep_the_original_document_and_cannot_claim_the_new_one() {
    let (b, s, p) = connected();
    let id = b.targets().remove(0).id;
    let worker = {
        let b = b.clone();
        thread::spawn(move || b.submit(&id, "v1", "1", Duration::from_secs(1)))
    };
    let c = receive(&b, &s);
    b.report(
        &s,
        Report {
            pages: vec![p.clone()],
            receipts: vec![ack(&c)],
            logs: vec![],
        },
    )
    .unwrap();
    worker.join().unwrap().unwrap();
    let newer = Page {
        generation: "document2".into(),
        ..p
    };
    let log = AgentLog {
        request_id: c.request_id,
        revision: c.revision,
        page: c.page,
        generation: c.generation,
        level: "log".into(),
        message: "late callback".into(),
        source: "injectra://request".into(),
        user_source: "injectra://user/page.js".into(),
        line: 1,
    };
    let mut wrong = log.clone();
    wrong.generation = newer.generation.clone();
    b.report(
        &s,
        Report {
            pages: vec![newer],
            receipts: vec![],
            logs: vec![wrong, log],
        },
    )
    .unwrap();
    let logs = b
        .events(0)
        .into_iter()
        .filter(|e| e.kind == "console")
        .collect::<Vec<_>>();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].generation.as_deref(), Some("document1"));
}

#[test]
fn subframes_are_excluded_from_default_targets_and_isolated_on_reload() {
    use injectra_web::{PageContext, WebBackend};
    let (b, s, p) = connected();
    let sub = Page {
        id: "1_frame_2_3".into(),
        generation: "subgen1".into(),
        title: "inner-frame".into(),
        url: "file:///subframe.html".into(),
        context_kind: Some(ContextKind::SubFrame),
        parent_page: Some("1".into()),
        frame_id: Some("2_3".into()),
        depth: Some(1),
        name: Some("inner-frame".into()),
        guest_type: None,
    };
    b.report(
        &s,
        Report {
            pages: vec![p.clone(), sub.clone()],
            receipts: vec![],
            logs: vec![],
        },
    )
    .unwrap();

    let backend = BootstrapBackend::new(b.clone());
    assert_eq!(backend.targets().unwrap().len(), 1);
    let all = backend.targets_with_frames().unwrap();
    assert_eq!(all.len(), 2);
    let main_target = all
        .iter()
        .find(|t| t.context == PageContext::MainFrame)
        .unwrap();
    let sub_target = all
        .iter()
        .find(|t| matches!(t.context, PageContext::SubFrame { .. }))
        .unwrap();
    assert_eq!(
        sub_target.context,
        PageContext::SubFrame {
            parent_id: main_target.reference.key().to_owned(),
            frame_id: "2_3".into(),
            depth: 1,
            name: Some("inner-frame".into()),
        }
    );

    let sub_ref = sub_target.reference.clone();
    let mut sess = backend.connect(&sub_ref).unwrap();
    let responder = {
        let b = b.clone();
        let s = s.clone();
        let p = p.clone();
        let sub = sub.clone();
        thread::spawn(move || {
            let cmd = receive(&b, &s);
            assert_eq!(cmd.page, "1_frame_2_3");
            b.report(
                &s,
                Report {
                    pages: vec![p, sub],
                    receipts: vec![ack(&cmd)],
                    logs: vec![],
                },
            )
            .unwrap();
        })
    };
    assert_eq!(sess.evaluate_page("1+1").unwrap(), 7);
    responder.join().unwrap();

    // Reloading only the subframe invalidates sub_ref while keeping main frame generation alive.
    let sub_reloaded = Page {
        id: "1_frame_2_3".into(),
        generation: "subgen2".into(),
        title: "inner-frame".into(),
        url: "file:///subframe.html?v=2".into(),
        context_kind: Some(ContextKind::SubFrame),
        parent_page: Some("1".into()),
        frame_id: Some("2_3".into()),
        depth: Some(1),
        name: Some("inner-frame".into()),
        guest_type: None,
    };
    b.report(
        &s,
        Report {
            pages: vec![p, sub_reloaded],
            receipts: vec![],
            logs: vec![],
        },
    )
    .unwrap();
    assert!(backend.connect(&main_target.reference).is_ok());
    assert!(backend.connect(&sub_ref).is_err());
}

#[test]
fn guest_views_are_excluded_from_default_targets_but_included_with_frames() {
    use injectra_web::{PageContext, WebBackend};
    let (b, s, main) = connected();
    let guest = Page {
        id: "1_guest_2".into(),
        generation: "ggen1".into(),
        title: "embedded".into(),
        url: "https://guest.test/".into(),
        context_kind: Some(ContextKind::GuestView),
        parent_page: Some("1".into()),
        frame_id: None,
        depth: None,
        name: None,
        guest_type: Some("webview".into()),
    };
    b.report(
        &s,
        Report {
            pages: vec![main, guest],
            receipts: vec![],
            logs: vec![],
        },
    )
    .unwrap();
    let backend = BootstrapBackend::new(b);
    let default_targets = backend.targets().unwrap();
    assert_eq!(default_targets.len(), 1);
    assert_eq!(default_targets[0].context, PageContext::MainFrame);
    let all_targets = backend.targets_with_frames().unwrap();
    assert_eq!(all_targets.len(), 2);
    assert!(
        all_targets
            .iter()
            .any(|t| matches!(t.context, PageContext::GuestView { .. }))
    );
}

#[test]
fn targets_are_deterministically_ordered_across_multi_window_pages() {
    let (b, s, _) = connected();
    let mk = |id: &str| Page {
        id: id.into(),
        generation: format!("g-{id}"),
        title: format!("Page {id}"),
        url: format!("https://example.test/{id}"),
        context_kind: None,
        parent_page: None,
        frame_id: None,
        depth: None,
        name: None,
        guest_type: None,
    };
    b.report(
        &s,
        Report {
            pages: vec![mk("10"), mk("2"), mk("1_frame_2_3"), mk("1")],
            receipts: vec![],
            logs: vec![],
        },
    )
    .unwrap();
    let ordered: Vec<String> = b.targets().into_iter().map(|t| t.page).collect();
    assert_eq!(ordered, vec!["1", "1_frame_2_3", "2", "10"]);
}
