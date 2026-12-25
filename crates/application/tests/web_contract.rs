mod fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/support/bundle.rs"
    ));
}
use injectra_application::{apply, eval, execute, list};
use injectra_core::{BackendId, Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{PAGE_EVALUATE, WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Backend {
    id: BackendId,
    connects: Cell<usize>,
    programs: Rc<RefCell<Vec<String>>>,
    caps: Vec<Capability>,
    wrong_target: bool,
    fail: bool,
}
impl Backend {
    fn page() -> Self {
        Self {
            id: BackendId::fresh(),
            connects: Cell::new(0),
            programs: Rc::default(),
            caps: vec![PAGE_EVALUATE],
            wrong_target: false,
            fail: false,
        }
    }
    fn target(&self) -> TargetRef {
        TargetRef::new(&self.id, "same-key")
    }
}
struct Session {
    target: TargetRef,
    programs: Rc<RefCell<Vec<String>>>,
    caps: Vec<Capability>,
    fail: bool,
}
impl WebSession for Session {
    fn target(&self) -> &TargetRef {
        &self.target
    }
    fn capabilities(&self) -> &[Capability] {
        &self.caps
    }
    fn evaluate_page(&mut self, source: &str) -> Result<Value> {
        self.programs.borrow_mut().push(source.into());
        if self.fail {
            return Err(Error::new(
                ErrorKind::Connection,
                Phase::Execute,
                Certainty::Unknown,
                "lost after submit",
            )
            .caused_by(std::io::Error::other("transport source")));
        }
        Ok(json!({"fixture":true}))
    }
}
impl WebBackend for Backend {
    fn id(&self) -> &BackendId {
        &self.id
    }
    fn targets(&self) -> Result<Vec<WebTarget>> {
        Ok(vec![])
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        self.connects.set(self.connects.get() + 1);
        Ok(Box::new(Session {
            target: if self.wrong_target {
                TargetRef::new(&self.id, "other")
            } else {
                target.clone()
            },
            programs: self.programs.clone(),
            caps: self.caps.clone(),
            fail: self.fail,
        }))
    }
}
#[test]
fn the_same_bundle_program_is_reused_across_backends() {
    let a = Backend::page();
    let b = Backend::page();
    let input = fixture::BundleFixture::new();
    apply(&a, &a.target(), &input.manifest).unwrap();
    apply(&b, &b.target(), &input.manifest).unwrap();
    assert_eq!(*a.programs.borrow(), *b.programs.borrow());
    assert!(a.programs.borrow()[0].contains("injectraRuntime"));
}
#[test]
fn foreign_target_is_rejected_before_connecting() {
    let a = Backend::page();
    let b = Backend::page();
    assert_eq!(
        execute(&b, &a.target(), "1").unwrap_err().certainty,
        Certainty::NotExecuted
    );
    assert_eq!(b.connects.get(), 0);
}
#[test]
fn generic_javascript_and_mismatched_session_cannot_execute_page_payloads() {
    let mut backend = Backend::page();
    backend.caps = vec![Capability("js.evaluate")];
    assert_eq!(
        execute(&backend, &backend.target(), "1").unwrap_err().kind,
        ErrorKind::Unsupported
    );
    assert!(backend.programs.borrow().is_empty());
    backend.caps = vec![PAGE_EVALUATE];
    backend.wrong_target = true;
    assert_eq!(
        execute(&backend, &backend.target(), "1").unwrap_err().kind,
        ErrorKind::InvalidInput
    );
    assert!(backend.programs.borrow().is_empty());
}
#[test]
fn unknown_execution_and_source_survive_without_retry() {
    let mut backend = Backend::page();
    backend.fail = true;
    let error = execute(&backend, &backend.target(), "sideEffect()").unwrap_err();
    assert_eq!(error.certainty, Certainty::Unknown);
    assert_eq!(error.phase, Phase::Execute);
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(backend.programs.borrow().len(), 1);
}

#[test]
fn dev_revisions_track_content_and_keep_unknown_attempts_distinct_from_saves() {
    use injectra_application::dev::{Revision, Updates};
    let fixture = fixture::BundleFixture::new();
    let first = Revision::load(&fixture.manifest).unwrap();
    assert_eq!(first.hash, Revision::load(&fixture.manifest).unwrap().hash);
    std::fs::write(
        fixture.manifest.parent().unwrap().join("style.css"),
        "body {color: pink}",
    )
    .unwrap();
    let next = Revision::load(&fixture.manifest).unwrap();
    assert_ne!(first.hash, next.hash);
    let mut backend = Backend::page();
    backend.fail = true;
    let mut updates = Updates::default();
    assert!(updates.changed(&next));
    assert_eq!(
        updates
            .apply(&backend, &backend.target(), &next)
            .unwrap_err()
            .certainty,
        Certainty::Unknown
    );
    assert!(!updates.changed(&next));
    assert!(updates.changed(&first));
    assert_eq!(backend.programs.borrow().len(), 1);
    std::fs::write(&fixture.manifest, "{").unwrap();
    assert!(Revision::load(&fixture.manifest).is_err());
}

#[test]
fn list_and_eval_reuse_contracts_and_preserve_certainty_without_retry() {
    let a = Backend::page();
    let b = Backend::page();
    list(&a, &a.target()).unwrap();
    list(&b, &b.target()).unwrap();
    assert_eq!(*a.programs.borrow(), *b.programs.borrow());
    assert!(a.programs.borrow()[0].contains(r#""operation":"list""#));

    let mut missing_cap = Backend::page();
    missing_cap.caps = vec![Capability("js.evaluate")];
    assert_eq!(
        list(&missing_cap, &missing_cap.target()).unwrap_err().kind,
        ErrorKind::Unsupported
    );
    assert!(missing_cap.programs.borrow().is_empty());

    let blank = Backend::page();
    let err = eval(&blank, &blank.target(), "   ").unwrap_err();
    assert_eq!(err.certainty, Certainty::NotExecuted);
    assert_eq!(blank.connects.get(), 0);

    let mut failing = Backend::page();
    failing.fail = true;
    let err = eval(&failing, &failing.target(), "document.title").unwrap_err();
    assert_eq!(err.certainty, Certainty::Unknown);
    assert_eq!(failing.programs.borrow().len(), 1);
}

#[test]
fn policy_blocked_mount_error_is_separated_from_script_execution_error() {
    struct CustomErrBackend {
        id: BackendId,
        msg: &'static str,
    }
    struct CustomErrSession {
        target: TargetRef,
        msg: &'static str,
    }
    impl WebSession for CustomErrSession {
        fn target(&self) -> &TargetRef {
            &self.target
        }
        fn capabilities(&self) -> &[Capability] {
            &[PAGE_EVALUATE]
        }
        fn evaluate_page(&mut self, _source: &str) -> Result<Value> {
            Err(Error::new(
                ErrorKind::Execution,
                Phase::Execute,
                Certainty::Executed,
                self.msg,
            ))
        }
    }
    impl WebBackend for CustomErrBackend {
        fn id(&self) -> &BackendId {
            &self.id
        }
        fn discovery_capabilities(&self) -> &[Capability] {
            const CAPS: &[Capability] = &[
                injectra_web::WEB_TARGETS_FRAMES,
                injectra_web::WEB_TARGETS_GUEST_VIEW,
            ];
            CAPS
        }
        fn targets(&self) -> Result<Vec<WebTarget>> {
            Ok(vec![])
        }
        fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
            Ok(Box::new(CustomErrSession {
                target: target.clone(),
                msg: self.msg,
            }))
        }
    }

    let policy_backend = CustomErrBackend {
        id: BackendId::fresh(),
        msg: "[injectra:policy:html-mount] TrustedHTML required",
    };
    let policy_err = execute(
        &policy_backend,
        &TargetRef::new(&policy_backend.id, "p1"),
        "x",
    )
    .unwrap_err();
    assert_eq!(policy_err.kind, ErrorKind::PolicyBlocked);
    assert_eq!(policy_err.phase, Phase::Execute);
    assert_eq!(policy_err.certainty, Certainty::Executed);

    let script_backend = CustomErrBackend {
        id: BackendId::fresh(),
        msg: "ReferenceError: foo is not defined",
    };
    let script_err = execute(
        &script_backend,
        &TargetRef::new(&script_backend.id, "p1"),
        "x",
    )
    .unwrap_err();
    assert_eq!(script_err.kind, ErrorKind::Execution);
    assert_eq!(script_err.certainty, Certainty::Executed);
}

#[test]
fn preload_watch_and_targets_wait_enforce_capabilities_lifecycle_and_no_retry_on_unknown() {
    use injectra_application::{PreloadOptions, preload_watch, targets_wait};
    use injectra_web::{LifecycleEvent, PAGE_PRELOAD, PreloadRegistration, PreloadSession};
    use std::sync::atomic::AtomicBool;
    use std::time::Duration;

    let input = fixture::BundleFixture::new();

    // 1. Backends lacking PAGE_PRELOAD deterministically reject preload_watch before mutating.
    let no_preload = Backend::page();
    let err = preload_watch(
        &no_preload,
        &no_preload.target(),
        &input.manifest,
        &PreloadOptions {
            apply_now: true,
            remove_on_exit: false,
            duration_ms: 50,
            ready_file: None,
        },
        &AtomicBool::new(false),
    )
    .unwrap_err();
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::Unsupported, Certainty::NotExecuted)
    );

    // 2. Full mock preload lifecycle, ready_file atomic marker, navigation counting, and Unknown disconnect.
    struct LifecycleBackend {
        id: BackendId,
        fail_poll: bool,
        fail_apply: bool,
        empty_polls_before_target: Cell<usize>,
        eval_calls: Rc<Cell<usize>>,
        removed_scripts: Rc<RefCell<Vec<String>>>,
    }
    struct LifecycleSession {
        target: TargetRef,
        fail_poll: bool,
        fail_apply: bool,
        eval_calls: Rc<Cell<usize>>,
        removed_scripts: Rc<RefCell<Vec<String>>>,
        polled: bool,
    }
    impl WebSession for LifecycleSession {
        fn target(&self) -> &TargetRef {
            &self.target
        }
        fn capabilities(&self) -> &[Capability] {
            &[PAGE_EVALUATE, PAGE_PRELOAD]
        }
        fn evaluate_page(&mut self, _source: &str) -> Result<Value> {
            self.eval_calls.set(self.eval_calls.get() + 1);
            if self.fail_apply {
                return Err(Error::new(
                    ErrorKind::Connection,
                    Phase::Execute,
                    Certainty::Unknown,
                    "lost during initial apply",
                ));
            }
            Ok(json!({"status":"applied"}))
        }
        fn as_preload(&mut self) -> Option<&mut dyn PreloadSession> {
            Some(self)
        }
    }
    impl PreloadSession for LifecycleSession {
        fn add_preload_script(&mut self, source: &str) -> Result<PreloadRegistration> {
            assert!(source.contains(r#""waitMs":10000"#));
            Ok(PreloadRegistration {
                script_id: "pre-1".into(),
            })
        }
        fn remove_preload_script(&mut self, script_id: &str) -> Result<()> {
            self.removed_scripts.borrow_mut().push(script_id.into());
            Ok(())
        }
        fn poll_lifecycle(&mut self, _timeout: Duration) -> Result<Vec<LifecycleEvent>> {
            if self.fail_poll {
                return Err(Error::new(
                    ErrorKind::Connection,
                    Phase::Execute,
                    Certainty::Unknown,
                    "socket closed",
                ));
            }
            if !self.polled {
                self.polled = true;
                return Ok(vec![
                    LifecycleEvent::Navigated {
                        target_id: "t1".into(),
                        url: "https://example.test/next".into(),
                    },
                    LifecycleEvent::ChildAttached {
                        session_id: "s1".into(),
                        target_id: "c1".into(),
                        url: "https://sub.example.test/".into(),
                        preload_installed: true,
                    },
                ]);
            }
            Ok(vec![])
        }
    }
    impl WebBackend for LifecycleBackend {
        fn id(&self) -> &BackendId {
            &self.id
        }
        fn discovery_capabilities(&self) -> &[Capability] {
            const CAPS: &[Capability] = &[
                injectra_web::WEB_TARGETS_FRAMES,
                injectra_web::WEB_TARGETS_GUEST_VIEW,
            ];
            CAPS
        }
        fn targets(&self) -> Result<Vec<WebTarget>> {
            let left = self.empty_polls_before_target.get();
            if left > 0 {
                self.empty_polls_before_target.set(left - 1);
                return Ok(vec![]);
            }
            Ok(vec![WebTarget {
                reference: TargetRef::new(&self.id, "t1"),
                title: "t1".into(),
                url: "https://example.test".into(),
                context: injectra_web::PageContext::MainFrame,
            }])
        }
        fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
            Ok(Box::new(LifecycleSession {
                target: target.clone(),
                fail_poll: self.fail_poll,
                fail_apply: self.fail_apply,
                eval_calls: self.eval_calls.clone(),
                removed_scripts: self.removed_scripts.clone(),
                polled: false,
            }))
        }
    }

    let backend = LifecycleBackend {
        id: BackendId::fresh(),
        fail_poll: false,
        fail_apply: false,
        empty_polls_before_target: Cell::new(2),
        eval_calls: Rc::default(),
        removed_scripts: Rc::default(),
    };
    let found = targets_wait(&backend, false, 1000, 50).unwrap();
    assert_eq!(found.len(), 1);

    let ready_dir = fixture::BundleFixture::new();
    let ready_file = ready_dir.manifest.parent().unwrap().join("ready.json");
    let receipt = preload_watch(
        &backend,
        &found[0].reference,
        &input.manifest,
        &PreloadOptions {
            apply_now: true,
            remove_on_exit: true,
            duration_ms: 80,
            ready_file: Some(ready_file.clone()),
        },
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(receipt["navigations"], json!(1));
    assert_eq!(receipt["auto_attached"], json!(1));
    assert_eq!(receipt["removed_preload"], json!(true));
    assert!(ready_file.exists());
    assert_eq!(*backend.removed_scripts.borrow(), vec!["pre-1"]);
    assert_eq!(backend.eval_calls.get(), 2);

    // 3. Disconnect / Unknown error during initial apply or poll never retries.
    let failing_apply = LifecycleBackend {
        id: BackendId::fresh(),
        fail_poll: false,
        fail_apply: true,
        empty_polls_before_target: Cell::new(0),
        eval_calls: Rc::default(),
        removed_scripts: Rc::default(),
    };
    let err = preload_watch(
        &failing_apply,
        &TargetRef::new(&failing_apply.id, "t1"),
        &input.manifest,
        &PreloadOptions {
            apply_now: true,
            remove_on_exit: false,
            duration_ms: 100,
            ready_file: None,
        },
        &AtomicBool::new(false),
    )
    .unwrap_err();
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::Connection, Certainty::Unknown)
    );
    assert_eq!(failing_apply.eval_calls.get(), 1);
    assert_eq!(*failing_apply.removed_scripts.borrow(), vec!["pre-1"]);

    let failing_poll = LifecycleBackend {
        id: BackendId::fresh(),
        fail_poll: true,
        fail_apply: false,
        empty_polls_before_target: Cell::new(0),
        eval_calls: Rc::default(),
        removed_scripts: Rc::default(),
    };
    let err = preload_watch(
        &failing_poll,
        &TargetRef::new(&failing_poll.id, "t1"),
        &input.manifest,
        &PreloadOptions {
            apply_now: true,
            remove_on_exit: false,
            duration_ms: 100,
            ready_file: None,
        },
        &AtomicBool::new(false),
    )
    .unwrap_err();
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::Connection, Certainty::Unknown)
    );
    assert_eq!(failing_poll.eval_calls.get(), 1);
}

#[test]
fn select_targets_wait_handles_delayed_hits_subframes_ambiguity_and_timeout() {
    use injectra_application::select_targets_wait;
    use injectra_web::{ContextFilter, MatchCardinality, PageContext, TargetSelector};

    struct SelectorBackend {
        id: BackendId,
        polls_before_appear: Cell<usize>,
        targets_seq: RefCell<Vec<WebTarget>>,
        frames_calls: Cell<usize>,
    }
    impl WebBackend for SelectorBackend {
        fn id(&self) -> &BackendId {
            &self.id
        }
        fn discovery_capabilities(&self) -> &[Capability] {
            const CAPS: &[Capability] = &[
                injectra_web::WEB_TARGETS_FRAMES,
                injectra_web::WEB_TARGETS_GUEST_VIEW,
            ];
            CAPS
        }
        fn targets(&self) -> Result<Vec<WebTarget>> {
            let rem = self.polls_before_appear.get();
            if rem > 0 {
                self.polls_before_appear.set(rem - 1);
                return Ok(Vec::new());
            }
            Ok(self
                .targets_seq
                .borrow()
                .iter()
                .filter(|t| matches!(t.context, PageContext::MainFrame))
                .cloned()
                .collect())
        }
        fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
            self.frames_calls.set(self.frames_calls.get() + 1);
            let rem = self.polls_before_appear.get();
            if rem > 0 {
                self.polls_before_appear.set(rem - 1);
                return Ok(Vec::new());
            }
            Ok(self.targets_seq.borrow().clone())
        }
        fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
            Ok(Box::new(Session {
                target: target.clone(),
                programs: Rc::default(),
                caps: vec![PAGE_EVALUATE],
                fail: false,
            }))
        }
    }

    let id = BackendId::fresh();
    let sample_targets = vec![
        WebTarget {
            reference: TargetRef::new(&id, "m1"),
            title: "Main Page".into(),
            url: "https://app.local/main".into(),
            context: PageContext::MainFrame,
        },
        WebTarget {
            reference: TargetRef::new(&id, "m2"),
            title: "Main Clone".into(),
            url: "https://app.local/clone".into(),
            context: PageContext::MainFrame,
        },
        WebTarget {
            reference: TargetRef::new(&id, "s1"),
            title: "Frame".into(),
            url: "https://app.local/frame".into(),
            context: PageContext::SubFrame {
                parent_id: "m1".into(),
                frame_id: "f1".into(),
                depth: 1,
                name: None,
            },
        },
    ];

    // 1. Delayed appearance succeeds inside wait_ms
    let delayed = SelectorBackend {
        id: id.clone(),
        polls_before_appear: Cell::new(2),
        targets_seq: RefCell::new(sample_targets.clone()),
        frames_calls: Cell::new(0),
    };
    let main_sel = TargetSelector {
        url_glob: Some("*/main".into()),
        ..Default::default()
    };
    let hits = select_targets_wait(&delayed, &main_sel, 500, 50).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].reference.key(), "m1");
    assert_eq!(delayed.frames_calls.get(), 0);

    // 2. AmbiguousTarget fails immediately without waiting
    let amb_backend = SelectorBackend {
        id: id.clone(),
        polls_before_appear: Cell::new(0),
        targets_seq: RefCell::new(sample_targets.clone()),
        frames_calls: Cell::new(0),
    };
    let amb_sel = TargetSelector {
        title_contains: Some("Main".into()),
        cardinality: MatchCardinality::ExactOne,
        ..Default::default()
    };
    let started = std::time::Instant::now();
    let amb_err = select_targets_wait(&amb_backend, &amb_sel, 2_000, 50).unwrap_err();
    assert_eq!(
        (amb_err.kind, amb_err.certainty),
        (ErrorKind::AmbiguousTarget, Certainty::NotExecuted)
    );
    assert!(started.elapsed() < std::time::Duration::from_millis(500));

    // 3. SubFrame selector routes through targets_with_frames
    let sub_sel = TargetSelector {
        url_prefix: Some("https://app.local/frame".into()),
        context: ContextFilter::SubFrame,
        ..Default::default()
    };
    let sub_hits = select_targets_wait(&amb_backend, &sub_sel, 0, 50).unwrap();
    assert_eq!(sub_hits[0].reference.key(), "s1");
    assert_eq!(amb_backend.frames_calls.get(), 1);

    // 4. Timeout returns TargetNotFound / NotExecuted
    let missing_sel = TargetSelector {
        url_exact: Some("https://never.local/x".into()),
        ..Default::default()
    };
    let timeout_err = select_targets_wait(&amb_backend, &missing_sel, 120, 50).unwrap_err();
    assert_eq!(
        (timeout_err.kind, timeout_err.certainty),
        (ErrorKind::TargetNotFound, Certainty::NotExecuted)
    );
}

#[test]
fn discovery_capabilities_fail_fast_and_title_resolution_is_lazy_and_prefiltered() {
    use injectra_application::select_targets_wait;
    use injectra_web::{
        ContextFilter, MatchCardinality, PageContext, TargetSelector, WEB_TARGETS_FRAMES,
    };
    use std::cell::{Cell, RefCell};

    struct CapBackend {
        id: BackendId,
        caps: Vec<Capability>,
        targets: Vec<WebTarget>,
        list_calls: Cell<usize>,
        resolved_urls: RefCell<Vec<Vec<String>>>,
    }

    impl WebBackend for CapBackend {
        fn id(&self) -> &BackendId {
            &self.id
        }
        fn discovery_capabilities(&self) -> &[Capability] {
            &self.caps
        }
        fn targets(&self) -> Result<Vec<WebTarget>> {
            self.list_calls.set(self.list_calls.get() + 1);
            Ok(self.targets.clone())
        }
        fn resolve_target_titles(&self, targets: &mut [WebTarget]) -> Result<()> {
            self.resolved_urls
                .borrow_mut()
                .push(targets.iter().map(|t| t.url.clone()).collect());
            for target in targets {
                if target.url == "https://app.local/workspace" {
                    target.title = "Real Workspace Title".into();
                }
            }
            Ok(())
        }
        fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
            Ok(Box::new(Session {
                target: target.clone(),
                programs: Rc::default(),
                caps: vec![PAGE_EVALUATE],
                fail: false,
            }))
        }
    }

    let id = BackendId::fresh();
    let targets = vec![
        WebTarget {
            reference: TargetRef::new(&id, "t-about"),
            title: "about:home".into(),
            url: "about:home".into(),
            context: PageContext::MainFrame,
        },
        WebTarget {
            reference: TargetRef::new(&id, "t-work"),
            title: "https://app.local/workspace".into(),
            url: "https://app.local/workspace".into(),
            context: PageContext::MainFrame,
        },
    ];

    // 1. MainFrame-only backend fails fast with Unsupported (0 polls) on SubFrame / GuestView / parent_url_glob.
    let main_only = CapBackend {
        id: id.clone(),
        caps: vec![],
        targets: targets.clone(),
        list_calls: Cell::new(0),
        resolved_urls: RefCell::new(Vec::new()),
    };
    for sel in [
        TargetSelector {
            context: ContextFilter::SubFrame,
            ..Default::default()
        },
        TargetSelector {
            context: ContextFilter::GuestView,
            ..Default::default()
        },
        TargetSelector {
            context: ContextFilter::Any,
            parent_url_glob: Some("*app.local*".into()),
            ..Default::default()
        },
    ] {
        let err = select_targets_wait(&main_only, &sel, 5000, 50).unwrap_err();
        assert_eq!(
            (err.kind, err.phase, err.certainty),
            (
                ErrorKind::Unsupported,
                Phase::Discover,
                Certainty::NotExecuted
            )
        );
    }
    assert_eq!(main_only.list_calls.get(), 0);

    // ContextFilter::Any without frame-specific predicates still works on MainFrame-only backends.
    let any_ok = select_targets_wait(
        &main_only,
        &TargetSelector {
            url_prefix: Some("https://app.local".into()),
            context: ContextFilter::Any,
            cardinality: MatchCardinality::ExactOne,
            ..Default::default()
        },
        0,
        50,
    )
    .unwrap();
    assert_eq!(any_ok.len(), 1);
    assert!(main_only.resolved_urls.borrow().is_empty());

    // 2. SubFrame-only backend (e.g. Gecko BiDi) still rejects GuestView immediately.
    let frames_only = CapBackend {
        id: id.clone(),
        caps: vec![WEB_TARGETS_FRAMES],
        targets,
        list_calls: Cell::new(0),
        resolved_urls: RefCell::new(Vec::new()),
    };
    let guest_err = select_targets_wait(
        &frames_only,
        &TargetSelector {
            context: ContextFilter::GuestView,
            ..Default::default()
        },
        5000,
        50,
    )
    .unwrap_err();
    assert_eq!(guest_err.kind, ErrorKind::Unsupported);
    assert_eq!(frames_only.list_calls.get(), 0);

    // 3. Title selector pre-filters url_exclude_globs BEFORE invoking resolve_target_titles.
    let matched = select_targets_wait(
        &frames_only,
        &TargetSelector {
            url_exclude_globs: vec!["about:*".into()],
            title_exact: Some("Real Workspace Title".into()),
            context: ContextFilter::MainFrame,
            cardinality: MatchCardinality::ExactOne,
            ..Default::default()
        },
        0,
        50,
    )
    .unwrap();
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].reference.key(), "t-work");
    assert_eq!(matched[0].title, "Real Workspace Title");
    assert_eq!(
        *frames_only.resolved_urls.borrow(),
        vec![vec!["https://app.local/workspace".to_owned()]]
    );
}
