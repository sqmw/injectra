//! Ephemeral in-process Bootstrap CLI session with exclusive `dev.lock` and `Journal` fencing.
use crate::dev::journal::Journal;
use injectra_bootstrap::{BootstrapBackend, BootstrapHost};
use injectra_core::{Capability, Certainty, Error, ErrorKind, Result, TargetRef};
use injectra_preparation::PreparedArtifact;
use injectra_web::{WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    sync::{Arc, atomic::AtomicBool},
    time::Duration,
};

const DEFAULT_BOOTSTRAP_CONNECT_WAIT_MS: u64 = 5_000;

#[derive(Clone, Debug)]
pub(crate) enum BootstrapAccess {
    ReadOnly,
    Mutating { acknowledge_unknown: Option<String> },
}

/// Ephemeral `BootstrapHost` wrapper implementing `WebBackend` for stateless CLI commands and
/// `recipe run --artifact`.
///
/// Field declaration order guarantees `host` drops (sending `503 + Connection: close` and closing
/// the TCP listener) strictly BEFORE `_lock` releases `dev.lock`.
pub(crate) struct ManagedBootstrapBackend {
    backend: BootstrapBackend,
    host: BootstrapHost,
    artifact: PreparedArtifact,
    journal: Option<Arc<Journal>>,
    _lock: fs::File,
}

impl ManagedBootstrapBackend {
    pub(crate) fn open(
        artifact_path: &Path,
        access: BootstrapAccess,
        wait_ms: u64,
    ) -> Result<Self> {
        let artifact = PreparedArtifact::load(artifact_path)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(artifact.root().join("dev.lock"))?;
        lock.try_lock().map_err(|err| match err {
            fs::TryLockError::WouldBlock => Error::prepare(
                ErrorKind::Connection,
                "Another Injectra command owns this artifact",
            ),
            fs::TryLockError::Error(io_err) => io_err.into(),
        })?;
        let journal = match access {
            BootstrapAccess::ReadOnly => None,
            BootstrapAccess::Mutating {
                acknowledge_unknown,
            } => Some(Arc::new(Journal::open(
                artifact.root(),
                acknowledge_unknown.as_deref(),
            )?)),
        };
        let address = artifact
            .controller_origin
            .trim_start_matches("http://")
            .trim_end_matches('/');
        let host = BootstrapHost::start(address, &artifact.id, &artifact.bridge_key()?)?;
        let stop = AtomicBool::new(false);
        let ready_wait = Duration::from_millis(wait_ms.max(DEFAULT_BOOTSTRAP_CONNECT_WAIT_MS));
        let _ = host.wait_for_ready(ready_wait, &stop);
        let backend = host.backend();
        Ok(Self {
            backend,
            host,
            artifact,
            journal,
            _lock: lock,
        })
    }

    pub(crate) fn artifact(&self) -> &PreparedArtifact {
        &self.artifact
    }

    pub(crate) fn connected_pid(&self) -> Option<u32> {
        self.host
            .broker()
            .targets()
            .first()
            .map(|t| t.pid)
            .or(self.artifact.attached_pid)
    }
}

impl WebBackend for ManagedBootstrapBackend {
    fn id(&self) -> &injectra_core::BackendId {
        self.backend.id()
    }

    fn discovery_capabilities(&self) -> &[Capability] {
        self.backend.discovery_capabilities()
    }

    fn targets(&self) -> Result<Vec<WebTarget>> {
        self.backend.targets()
    }

    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        self.backend.targets_with_frames()
    }

    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        let Some(journal) = &self.journal else {
            return self.backend.connect(target);
        };
        // Validate target connectivity through the underlying backend before allocating a journaled session.
        let _ = self.backend.connect(target)?;
        Ok(Box::new(JournaledBootstrapSession {
            target: target.clone(),
            backend: BootstrapBackend::new(self.host.broker()),
            journal: journal.clone(),
        }))
    }
}

struct JournaledBootstrapSession {
    target: TargetRef,
    backend: BootstrapBackend,
    journal: Arc<Journal>,
}

impl WebSession for JournaledBootstrapSession {
    fn target(&self) -> &TargetRef {
        &self.target
    }

    fn capabilities(&self) -> &[Capability] {
        const CAPS: &[Capability] = &[injectra_web::PAGE_EVALUATE];
        CAPS
    }

    fn evaluate_page(&mut self, source: &str) -> Result<Value> {
        let request_id = injectra_bootstrap::random_token();
        self.journal.begin(
            &request_id,
            "cli",
            self.target.key(),
            &json!({"op": "bootstrap-cli"}),
        )?;
        let scoped_backend = self.backend.for_submission(&request_id, "cli");
        let scoped_target = TargetRef::new(scoped_backend.id(), self.target.key().to_owned());
        let result = scoped_backend
            .connect(&scoped_target)
            .and_then(|mut s| s.evaluate_page(source));
        let certainty = match &result {
            Ok(_) => Certainty::Executed,
            Err(err) => err.certainty,
        };
        let receipt = json!({
            "event": "bootstrap-cli",
            "request_id": request_id,
            "target": self.target.key(),
            "certainty": certainty.as_str(),
            "result": result.as_ref().ok(),
            "error": result.as_ref().err().map(ToString::to_string),
        });
        self.journal.complete(&receipt, certainty)?;
        result
    }
}
