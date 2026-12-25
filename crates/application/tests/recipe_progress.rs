//! Owned, in-memory sessions. The backend never opens an application.
mod fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/support/bundle.rs"
    ));
}
use injectra_application::{DeliverySpec, PayloadBinding, execute_bindings};
use injectra_core::{BackendId, Capability, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_web::{
    LifecycleEvent, MatchCardinality, PAGE_EVALUATE, PAGE_PRELOAD, PageContext,
    PreloadRegistration, PreloadSession, TargetSelector, WebBackend, WebSession, WebTarget,
};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
    sync::atomic::AtomicBool,
};

#[derive(Default)]
struct Calls {
    registrations: Cell<usize>,
    evaluations: Cell<usize>,
    removals: Cell<usize>,
}
struct Backend {
    id: BackendId,
    pages: usize,
    snapshots: RefCell<VecDeque<Vec<usize>>>,
    calls: Rc<Calls>,
    eval_failure: Option<(usize, Certainty)>,
    fail_cleanup: bool,
}
impl Backend {
    fn new(pages: usize) -> Self {
        Self {
            id: BackendId::fresh(),
            pages,
            snapshots: RefCell::default(),
            calls: Rc::default(),
            eval_failure: None,
            fail_cleanup: false,
        }
    }
    fn changing(snapshots: impl IntoIterator<Item = Vec<usize>>) -> Self {
        Self {
            snapshots: RefCell::new(snapshots.into_iter().collect()),
            ..Self::new(0)
        }
    }
    fn failure(&self, bindings: &[PayloadBinding]) -> Error {
        execute_bindings(self, bindings, &AtomicBool::new(true)).unwrap_err()
    }
}
impl WebBackend for Backend {
    fn id(&self) -> &BackendId {
        &self.id
    }
    fn targets(&self) -> Result<Vec<WebTarget>> {
        let ids = self
            .snapshots
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| (0..self.pages).collect());
        Ok(ids
            .into_iter()
            .map(|i| WebTarget {
                reference: TargetRef::new(&self.id, i.to_string()),
                title: "fixture".into(),
                url: "about:blank".into(),
                context: PageContext::MainFrame,
            })
            .collect())
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        if target.key() == "1" {
            return Err(Error::new(
                ErrorKind::TargetNotFound,
                Phase::Connect,
                Certainty::NotExecuted,
                "closed",
            ));
        }
        Ok(Box::new(Session {
            target: target.clone(),
            calls: self.calls.clone(),
            eval_failure: self.eval_failure,
            fail_cleanup: self.fail_cleanup,
        }))
    }
}
struct Session {
    target: TargetRef,
    calls: Rc<Calls>,
    eval_failure: Option<(usize, Certainty)>,
    fail_cleanup: bool,
}
impl WebSession for Session {
    fn target(&self) -> &TargetRef {
        &self.target
    }
    fn capabilities(&self) -> &[Capability] {
        &[PAGE_EVALUATE, PAGE_PRELOAD]
    }
    fn evaluate_page(&mut self, _: &str) -> Result<Value> {
        let n = self.calls.evaluations.get() + 1;
        if let Some((at, certainty)) = self.eval_failure
            && n == at
        {
            if certainty != Certainty::NotExecuted {
                self.calls.evaluations.set(n);
            }
            return Err(
                Error::new(ErrorKind::Execution, Phase::Execute, certainty, "primary")
                    .caused_by(std::io::Error::other("original")),
            );
        }
        self.calls.evaluations.set(n);
        Ok(Value::Null)
    }
    fn as_preload(&mut self) -> Option<&mut dyn PreloadSession> {
        Some(self)
    }
}
impl PreloadSession for Session {
    fn add_preload_script(&mut self, _: &str) -> Result<PreloadRegistration> {
        self.calls
            .registrations
            .set(self.calls.registrations.get() + 1);
        Ok(PreloadRegistration {
            script_id: "owned".into(),
        })
    }
    fn remove_preload_script(&mut self, id: &str) -> Result<()> {
        assert_eq!(id, "owned");
        self.calls.removals.set(self.calls.removals.get() + 1);
        if self.fail_cleanup {
            return Err(Error::new(
                ErrorKind::Connection,
                Phase::Execute,
                Certainty::Unknown,
                "lost",
            ));
        }
        Ok(())
    }
    fn poll_lifecycle(&mut self, _: std::time::Duration) -> Result<Vec<LifecycleEvent>> {
        Ok(vec![])
    }
}
fn binding(f: &fixture::BundleFixture) -> PayloadBinding {
    PayloadBinding {
        schema_version: 1,
        binding_id: "fixture".into(),
        bundle_manifest: Some(f.manifest.clone()),
        selector: Some(TargetSelector::default()),
        bind_as: None,
        target_alias: None,
        wait_ms: 0,
        poll_ms: 50,
        deliver: DeliverySpec::Apply,
    }
}

#[test]
fn exact_one_rechecks_ambiguity_after_the_first_binding() {
    let f = fixture::BundleFixture::new();
    let b = binding(&f);
    let backend = Backend::changing([vec![0], vec![0, 2]]);
    let err = backend.failure(&[b.clone(), b]);
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::AmbiguousTarget, Certainty::Executed)
    );
    assert_eq!(backend.calls.evaluations.get(), 1);
}

#[test]
fn delayed_and_rebuilt_pages_use_the_current_identity() {
    let f = fixture::BundleFixture::new();
    let mut b = binding(&f);
    b.wait_ms = 2_000;
    let backend = Backend::changing([vec![], vec![0], vec![2]]);
    let results = execute_bindings(&backend, &[b.clone(), b], &AtomicBool::new(false)).unwrap();
    assert_eq!(results[0]["executions"][0]["target"], "0");
    assert_eq!(results[1]["executions"][0]["target"], "2");
    assert_eq!(backend.calls.evaluations.get(), 2);
    assert!(backend.snapshots.borrow().is_empty());
}

#[test]
fn target_gone_before_first_submission_never_evaluates_a_replacement() {
    let f = fixture::BundleFixture::new();
    let backend = Backend::changing([vec![1], vec![2]]);
    let err = backend.failure(&[binding(&f)]);
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::TargetNotFound, Certainty::NotExecuted)
    );
    assert_eq!(backend.calls.evaluations.get(), 0);
    assert_eq!(backend.snapshots.borrow().len(), 1);
}

#[test]
fn rejected_selection_and_partial_first_binding_have_different_certainty() {
    let f = fixture::BundleFixture::new();
    let mut b = binding(&f);
    for (pages, kind) in [
        (0, ErrorKind::TargetNotFound),
        (2, ErrorKind::AmbiguousTarget),
    ] {
        let backend = Backend::new(pages);
        let err = backend.failure(std::slice::from_ref(&b));
        assert_eq!((err.kind, err.certainty), (kind, Certainty::NotExecuted));
        assert_eq!(backend.calls.evaluations.get(), 0);
    }
    b.selector.as_mut().unwrap().cardinality = MatchCardinality::AllMatching;
    let backend = Backend::new(3);
    let err = backend.failure(&[b]);
    assert_eq!(
        (err.kind, err.phase, err.certainty),
        (
            ErrorKind::TargetNotFound,
            Phase::Connect,
            Certainty::Executed
        )
    );
    assert_eq!(backend.calls.evaluations.get(), 1);
    assert!(err.to_string().contains("completed_targets=1/3"));
    assert!(err.to_string().contains("completed_bindings=0/1"));
}
#[test]
fn later_selection_failure_and_unknown_execution_preserve_progress() {
    let f = fixture::BundleFixture::new();
    let b = binding(&f);
    let mut absent = b.clone();
    absent.selector.as_mut().unwrap().title_exact = Some("gone".into());
    let backend = Backend::new(1);
    let err = backend.failure(&[b.clone(), absent]);
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::TargetNotFound, Certainty::Executed)
    );
    assert!(err.to_string().contains("completed_bindings=1/2"));
    for (at, certainty) in [
        (1, Certainty::Unknown),
        (2, Certainty::Unknown),
        (1, Certainty::Executed),
    ] {
        let mut backend = Backend::new(1);
        backend.eval_failure = Some((at, certainty));
        let err = backend.failure(&[b.clone(), b.clone(), b.clone()]);
        assert_eq!(err.certainty, certainty);
        assert_eq!(err.causes(), ["original"]);
        assert_eq!(backend.calls.evaluations.get(), at);
    }
}
#[test]
fn registration_is_preserved_on_marker_or_initial_apply_and_cleanup_failure() {
    let f = fixture::BundleFixture::new();
    let mut b = binding(&f);
    b.deliver = DeliverySpec::Preload {
        skip_initial_apply: false,
        remove_on_exit: false,
        duration_ms: 1,
        ready_file: Some(f.manifest.join("ready")),
    };
    let backend = Backend::new(1);
    let err = backend.failure(std::slice::from_ref(&b));
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::Io, Certainty::Executed)
    );
    assert_eq!(backend.calls.registrations.get(), 1);
    assert_eq!(backend.calls.evaluations.get(), 1);
    assert_eq!(backend.calls.removals.get(), 1);
    for fail_cleanup in [false, true] {
        let mut backend = Backend::new(1);
        backend.eval_failure = Some((1, Certainty::NotExecuted));
        backend.fail_cleanup = fail_cleanup;
        let err = backend.failure(std::slice::from_ref(&b));
        assert_eq!(err.kind, ErrorKind::Execution);
        assert_eq!(err.causes(), ["original"]);
        assert_eq!(
            err.certainty,
            if fail_cleanup {
                Certainty::Unknown
            } else {
                Certainty::Executed
            }
        );
        assert_eq!(backend.calls.evaluations.get(), 0);
        assert_eq!(backend.calls.removals.get(), 1);
    }
}

#[test]
fn multi_op_bindings_and_bind_as_alias_enforce_live_identity_and_fail_closed_on_drift() {
    let f = fixture::BundleFixture::new();
    let mut apply_step = binding(&f);
    apply_step.binding_id = "apply-main".into();
    apply_step.bind_as = Some("main".into());

    let state_step = PayloadBinding {
        schema_version: 1,
        binding_id: "state-main".into(),
        bundle_manifest: None,
        selector: None,
        bind_as: None,
        target_alias: Some("main".into()),
        wait_ms: 0,
        poll_ms: 50,
        deliver: DeliverySpec::State,
    };
    let eval_step = PayloadBinding {
        binding_id: "eval-main".into(),
        deliver: DeliverySpec::Eval {
            expression: Some("document.title".into()),
            file: None,
        },
        ..state_step.clone()
    };
    let list_step = PayloadBinding {
        binding_id: "list-main".into(),
        deliver: DeliverySpec::List,
        ..state_step.clone()
    };
    let remove_step = PayloadBinding {
        binding_id: "remove-main".into(),
        deliver: DeliverySpec::Remove {
            bundle_id: "injectra.test.contract".into(),
        },
        ..state_step.clone()
    };

    // Happy path: all 5 ops execute over the same bound target without exposing target_id in bindings.
    let backend = Backend::new(1);
    let results = execute_bindings(
        &backend,
        &[
            apply_step.clone(),
            state_step.clone(),
            eval_step,
            list_step,
            remove_step.clone(),
        ],
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(results.len(), 5);
    assert_eq!(results[0]["mode"], "apply");
    assert_eq!(results[0]["bound_alias"], "main");
    assert_eq!(results[1]["mode"], "state");
    assert_eq!(results[1]["target_alias"], "main");
    assert_eq!(results[2]["mode"], "eval");
    assert_eq!(results[3]["mode"], "list");
    assert_eq!(results[4]["mode"], "remove");
    assert_eq!(results[4]["bundle_id"], "injectra.test.contract");
    assert_eq!(backend.calls.evaluations.get(), 5);

    // Drift path: target 0 disappears and is replaced by target 2 before target_alias step runs -> fail closed.
    let drifted = Backend::changing([vec![0], vec![2]]);
    let err = drifted.failure(&[apply_step, remove_step]);
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::TargetNotFound, Certainty::Executed)
    );
    assert!(err.to_string().contains("Bound target_alias 'main'"));
    assert!(err.to_string().contains("completed_bindings=1/2"));
    assert_eq!(drifted.calls.evaluations.get(), 1);
}
