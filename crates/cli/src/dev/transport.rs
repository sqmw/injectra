//! Transport abstraction decoupling `injectra dev` from Bootstrap-only preparation.
use crate::{
    args::{Backend, DevEndpoint},
    backend,
    dev::journal::Journal,
    endpoint::{ResolvedEndpoint, resolve_dev_endpoint},
};
use injectra_application::dev::{Revision, Updates};
use injectra_bootstrap::{BootstrapBackend, BootstrapHost, Broker};
use injectra_core::{Error, ErrorKind, Result, TargetRef};
use injectra_preparation::PreparedArtifact;
use injectra_web::{PageContext, WebBackend, WebTarget};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

pub(crate) enum TargetLiveness {
    Alive,
    Rebound,
    Stopped,
    Gone,
}

#[derive(Clone, Debug)]
struct BootstrapAffinity {
    instance: String,
    pid: u32,
    page: String,
    url: String,
}

#[derive(Clone, Debug)]
struct RuntimeAffinity {
    url: String,
    applied_bundle_id: Option<String>,
}

pub(crate) struct BootstrapDevTransport {
    backend: BootstrapBackend,
    // Drop host strictly before `_lock` so the loopback TCP port closes before releasing `dev.lock`.
    host: BootstrapHost,
    artifact: PreparedArtifact,
    journal: Journal,
    _lock: fs::File,
    launched_pid: Option<u32>,
    affinity: Option<BootstrapAffinity>,
    log_sequence: u64,
}

pub(crate) struct RuntimeDevTransport {
    backend_kind: Backend,
    backend: Box<dyn WebBackend>,
    state_dir: PathBuf,
    journal: Journal,
    _lock: fs::File,
    affinity: Option<RuntimeAffinity>,
    last_liveness_check: Instant,
}

pub(crate) enum DevTransport {
    Bootstrap(Box<BootstrapDevTransport>),
    Runtime(RuntimeDevTransport),
}

fn backend_slug(backend: Backend) -> &'static str {
    match backend {
        Backend::Cdp => "cdp",
        Backend::GeckoBidi => "gecko-bidi",
        Backend::ElectronGadget => "electron-gadget",
        Backend::Webkit => "webkit",
        Backend::Webview2 => "webview2",
        Backend::Bootstrap => "bootstrap",
    }
}

fn cache_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("INJECTRA_CACHE_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Some(dir) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir).join("injectra");
    }
    #[cfg(windows)]
    {
        if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir).join("injectra");
        }
        if let Some(dir) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir).join(".cache").join("injectra");
        }
    }
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home).join(".cache").join("injectra");
    }
    std::env::temp_dir().join("injectra")
}

fn endpoint_scope_key(resolved: &ResolvedEndpoint) -> String {
    match resolved {
        ResolvedEndpoint::Port(port) => format!("port:{port}"),
        ResolvedEndpoint::Pid(pid) => format!("pid:{pid}"),
        ResolvedEndpoint::Session(path) => {
            let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.clone());
            format!("session:{}", canonical.display())
        }
        ResolvedEndpoint::Artifact(path) => {
            let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.clone());
            format!("artifact:{}", canonical.display())
        }
    }
}

fn runtime_state_dir_in(cache: &Path, backend: Backend, resolved: &ResolvedEndpoint) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(b"injectra-runtime-dev-v1\0");
    hasher.update(backend_slug(backend).as_bytes());
    hasher.update(b"\0");
    hasher.update(endpoint_scope_key(resolved).as_bytes());
    let digest = hasher.finalize();
    let hex: String = digest[..12].iter().map(|b| format!("{b:02x}")).collect();
    cache.join("runtime-dev").join(hex)
}

fn private_create_dir_all(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(dir)?;
    }
    Ok(())
}

fn acquire_dev_lock(dir: &Path) -> Result<fs::File> {
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("dev.lock"))?;
    lock.try_lock().map_err(|err| match err {
        fs::TryLockError::WouldBlock => Error::prepare(
            ErrorKind::Connection,
            "Another dev command owns this target scope",
        ),
        fs::TryLockError::Error(io_err) => io_err.into(),
    })?;
    Ok(lock)
}

fn bundle_present(list_value: &Value, bundle_id: &str) -> bool {
    list_value["bundles"].as_array().is_some_and(|arr| {
        arr.iter()
            .any(|entry| entry["id"].as_str() == Some(bundle_id))
    })
}

const BOOTSTRAP_REBOUND_TIMEOUT: Duration = Duration::from_secs(15);

fn find_bootstrap_rebound_target(
    backend: &BootstrapBackend,
    broker: &Broker,
    affinity: &BootstrapAffinity,
    stop: &AtomicBool,
) -> Result<Option<WebTarget>> {
    find_bootstrap_rebound_target_with_timeout(
        backend,
        broker,
        affinity,
        stop,
        BOOTSTRAP_REBOUND_TIMEOUT,
    )
}

fn find_bootstrap_rebound_target_with_timeout(
    backend: &BootstrapBackend,
    broker: &Broker,
    affinity: &BootstrapAffinity,
    stop: &AtomicBool,
    timeout: Duration,
) -> Result<Option<WebTarget>> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let statuses = broker.targets();
        if let Some(matched) = statuses.iter().find(|s| {
            s.instance == affinity.instance
                && s.pid == affinity.pid
                && s.page == affinity.page
                && s.url == affinity.url
        }) && let Some(web_target) = backend
            .targets_with_frames()?
            .into_iter()
            .find(|t| t.reference.key() == matched.id)
        {
            return Ok(Some(web_target));
        }
        // Fail fast if the same page finished loading a different URL (D-031 same-URL contract).
        if statuses.iter().any(|s| {
            s.instance == affinity.instance
                && s.pid == affinity.pid
                && s.page == affinity.page
                && s.url != affinity.url
        }) {
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(100));
    }
    Ok(None)
}

impl BootstrapDevTransport {
    fn open(artifact_path: &Path, bundle: &Path, acknowledgement: Option<&str>) -> Result<Self> {
        let artifact = PreparedArtifact::load(artifact_path)?;
        let lock = acquire_dev_lock(artifact.root())?;
        let journal = Journal::open(artifact.root(), acknowledgement)?;
        // Validate source before starting the bridge or app; later editor saves stay tolerant.
        Revision::load(bundle)?;
        let address = artifact
            .controller_origin
            .trim_start_matches("http://")
            .trim_end_matches('/');
        let host = BootstrapHost::start(address, &artifact.id, &artifact.bridge_key()?)?;
        let backend = BootstrapBackend::new(host.broker());
        Ok(Self {
            backend,
            host,
            artifact,
            journal,
            _lock: lock,
            launched_pid: None,
            affinity: None,
            log_sequence: 0,
        })
    }

    fn prepare_and_emit_ready(&mut self, emit: &dyn Fn(Value)) -> Result<()> {
        let pid = injectra_preparation::launch(&self.artifact)?;
        self.launched_pid = Some(pid);
        emit(json!({
            "event": "dev-ready",
            "pid": pid,
            "artifact": self.artifact.artifact_file,
        }));
        Ok(())
    }

    fn initial_targets(&self, stop: &AtomicBool) -> Result<Option<Vec<WebTarget>>> {
        let start = Instant::now();
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let targets = self.backend.targets()?;
            if !targets.is_empty() {
                return Ok(Some(targets));
            }
            if start.elapsed() > Duration::from_secs(30) {
                return Err(Error::prepare(
                    ErrorKind::Connection,
                    format!(
                        "No dev page connected; inspect {}",
                        self.artifact.root().join("process.log").display()
                    ),
                ));
            }
            thread::sleep(Duration::from_millis(150));
        }
    }

    fn resolve_selected_target(&self, selected: &str) -> Result<WebTarget> {
        let broker = self.host.broker();
        let launched_pid = self.launched_pid.unwrap_or_default();
        self.backend
            .targets_with_frames()?
            .into_iter()
            .find(|t| {
                t.reference.key() == selected
                    || broker.targets().iter().any(|p| {
                        p.id == t.reference.key() && p.page == selected && p.pid == launched_pid
                    })
            })
            .ok_or_else(|| {
                Error::prepare(
                    ErrorKind::TargetNotFound,
                    "Specified target is not connected",
                )
            })
    }

    fn format_target_choices(&self, targets: &[WebTarget]) -> Value {
        let broker = self.host.broker();
        let statuses = broker.targets();
        Value::Array(
            targets
                .iter()
                .map(|t| {
                    json!({
                        "id": statuses.iter().find(|p| p.id == t.reference.key()).map(|p| p.page.clone()),
                        "title": t.title,
                        "url": t.url,
                    })
                })
                .collect(),
        )
    }

    fn record_affinity(&mut self, target: &WebTarget) {
        let broker = self.host.broker();
        self.affinity = broker
            .targets()
            .into_iter()
            .find(|p| p.id == target.reference.key())
            .map(|p| BootstrapAffinity {
                instance: p.instance,
                pid: p.pid,
                page: p.page,
                url: p.url,
            });
    }

    fn check_alive_or_rebind(
        &mut self,
        target: &mut WebTarget,
        reapply_on_reload: bool,
        stop: &AtomicBool,
        emit: &dyn Fn(Value),
    ) -> Result<TargetLiveness> {
        if self
            .backend
            .targets_with_frames()?
            .iter()
            .any(|t| t.reference == target.reference)
        {
            return Ok(TargetLiveness::Alive);
        }
        if reapply_on_reload
            && let Some(ref aff) = self.affinity
            && let Some(rebound) =
                find_bootstrap_rebound_target(&self.backend, &self.host.broker(), aff, stop)?
        {
            *target = rebound;
            emit(json!({
                "event": "target-rebound",
                "target": target.reference.key(),
                "page": aff.page,
                "url": target.url,
            }));
            return Ok(TargetLiveness::Rebound);
        }
        if stop.load(Ordering::Relaxed) {
            return Ok(TargetLiveness::Stopped);
        }
        Ok(TargetLiveness::Gone)
    }

    fn drain_logs(&mut self, emit: &dyn Fn(Value)) {
        for event in self.host.broker().events(self.log_sequence) {
            self.log_sequence = event.sequence;
            if event.kind == "console" {
                emit(json!({"event": "log", "data": event.data}));
            }
        }
    }
}

impl RuntimeDevTransport {
    fn open(
        backend_kind: Backend,
        resolved: ResolvedEndpoint,
        bundle: &Path,
        acknowledgement: Option<&str>,
    ) -> Result<Self> {
        let state_dir = runtime_state_dir_in(&cache_root(), backend_kind, &resolved);
        Self::open_with_state_dir(backend_kind, resolved, state_dir, bundle, acknowledgement)
    }

    fn open_with_state_dir(
        backend_kind: Backend,
        resolved: ResolvedEndpoint,
        state_dir: PathBuf,
        bundle: &Path,
        acknowledgement: Option<&str>,
    ) -> Result<Self> {
        private_create_dir_all(&state_dir)?;
        let lock = acquire_dev_lock(&state_dir)?;
        let journal = Journal::open(&state_dir, acknowledgement)?;
        Revision::load(bundle)?;
        let backend = backend::create_resolved(backend_kind, resolved)?;
        Ok(Self {
            backend_kind,
            backend,
            state_dir,
            journal,
            _lock: lock,
            affinity: None,
            last_liveness_check: Instant::now(),
        })
    }

    fn is_lightweight_loopback(&self) -> bool {
        matches!(self.backend_kind, Backend::Cdp | Backend::GeckoBidi)
    }

    fn prepare_and_emit_ready(&mut self, emit: &dyn Fn(Value)) -> Result<()> {
        emit(json!({
            "event": "dev-ready",
            "mode": "runtime",
            "backend": backend_slug(self.backend_kind),
            "state_dir": self.state_dir,
        }));
        Ok(())
    }

    fn initial_targets(&self, stop: &AtomicBool) -> Result<Option<Vec<WebTarget>>> {
        if !self.is_lightweight_loopback() {
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let targets = self.backend.targets()?;
            if targets.is_empty() {
                return Err(Error::prepare(
                    ErrorKind::TargetNotFound,
                    format!(
                        "No open Web targets found on {} backend; verify the target application has an active page",
                        backend_slug(self.backend_kind)
                    ),
                ));
            }
            return Ok(Some(targets));
        }
        let start = Instant::now();
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let targets = self.backend.targets()?;
            if !targets.is_empty() {
                return Ok(Some(targets));
            }
            if start.elapsed() > Duration::from_secs(5) {
                return Err(Error::prepare(
                    ErrorKind::TargetNotFound,
                    format!(
                        "No open Web targets found on {} backend within 5s",
                        backend_slug(self.backend_kind)
                    ),
                ));
            }
            thread::sleep(Duration::from_millis(150));
        }
    }

    fn resolve_selected_target(&self, selected: &str) -> Result<WebTarget> {
        if let Some(found) = self
            .backend
            .targets()?
            .into_iter()
            .find(|t| t.reference.key() == selected)
        {
            return Ok(found);
        }
        match self.backend.targets_with_frames() {
            Ok(all) => all
                .into_iter()
                .find(|t| t.reference.key() == selected)
                .ok_or_else(|| {
                    Error::prepare(
                        ErrorKind::TargetNotFound,
                        "Specified target is not connected",
                    )
                }),
            Err(err) if err.kind == ErrorKind::Unsupported => Err(Error::prepare(
                ErrorKind::TargetNotFound,
                "Specified target is not connected",
            )),
            Err(err) => Err(err),
        }
    }

    fn format_target_choices(&self, targets: &[WebTarget]) -> Value {
        Value::Array(
            targets
                .iter()
                .map(|t| {
                    json!({
                        "id": t.reference.key(),
                        "title": t.title,
                        "url": t.url,
                    })
                })
                .collect(),
        )
    }

    fn record_affinity(&mut self, target: &WebTarget) {
        self.affinity = Some(RuntimeAffinity {
            url: target.url.clone(),
            applied_bundle_id: None,
        });
        self.last_liveness_check = Instant::now();
    }

    fn note_applied(&mut self, bundle_id: &str) {
        if let Some(ref mut aff) = self.affinity {
            aff.applied_bundle_id = Some(bundle_id.to_owned());
        }
    }

    fn check_alive_or_rebind(
        &mut self,
        target: &mut WebTarget,
        reapply_on_reload: bool,
        stop: &AtomicBool,
        emit: &dyn Fn(Value),
    ) -> Result<TargetLiveness> {
        // Avoid idle Frida helper spawns on on-demand native bridges (WebView2/Gadget/WebKit).
        if !self.is_lightweight_loopback() {
            return Ok(if stop.load(Ordering::Relaxed) {
                TargetLiveness::Stopped
            } else {
                TargetLiveness::Alive
            });
        }
        if self.last_liveness_check.elapsed() < Duration::from_secs(1) {
            return Ok(TargetLiveness::Alive);
        }
        self.last_liveness_check = Instant::now();
        let live_targets = match if matches!(target.context, PageContext::MainFrame) {
            self.backend.targets()
        } else {
            self.backend.targets_with_frames()
        } {
            Ok(list) => list,
            Err(_) if stop.load(Ordering::Acquire) => return Ok(TargetLiveness::Stopped),
            Err(err) => return Err(err),
        };
        let Some(live) = live_targets
            .into_iter()
            .find(|t| t.reference == target.reference)
        else {
            return Ok(if stop.load(Ordering::Acquire) {
                TargetLiveness::Stopped
            } else {
                TargetLiveness::Gone
            });
        };
        if stop.load(Ordering::Acquire) {
            return Ok(TargetLiveness::Stopped);
        }
        if reapply_on_reload && let Some(ref mut aff) = self.affinity {
            if live.url != aff.url {
                return Ok(TargetLiveness::Gone);
            }
            if let Some(ref bid) = aff.applied_bundle_id {
                match injectra_application::list(self.backend.as_ref(), &target.reference) {
                    Ok(value) if !bundle_present(&value, bid) => {
                        aff.applied_bundle_id = None;
                        *target = live;
                        emit(json!({
                            "event": "target-rebound",
                            "target": target.reference.key(),
                            "url": target.url,
                        }));
                        return Ok(TargetLiveness::Rebound);
                    }
                    Ok(_) => {}
                    // Tolerate a transient RPC hiccup mid-reload and re-probe shortly.
                    Err(_) => {
                        self.last_liveness_check = Instant::now()
                            .checked_sub(Duration::from_millis(700))
                            .unwrap_or_else(Instant::now);
                    }
                }
            }
        }
        Ok(TargetLiveness::Alive)
    }
}

impl DevTransport {
    pub(crate) fn open(
        endpoint: DevEndpoint,
        bundle: &Path,
        acknowledgement: Option<&str>,
    ) -> Result<Self> {
        let (backend_kind, resolved) = resolve_dev_endpoint(endpoint)?;
        match (backend_kind, resolved) {
            (Backend::Bootstrap, ResolvedEndpoint::Artifact(artifact)) => {
                Ok(Self::Bootstrap(Box::new(BootstrapDevTransport::open(
                    &artifact,
                    bundle,
                    acknowledgement,
                )?)))
            }
            (kind, resolved) => Ok(Self::Runtime(RuntimeDevTransport::open(
                kind,
                resolved,
                bundle,
                acknowledgement,
            )?)),
        }
    }

    pub(crate) fn journal(&self) -> &Journal {
        match self {
            Self::Bootstrap(t) => &t.journal,
            Self::Runtime(t) => &t.journal,
        }
    }

    pub(crate) fn prepare_and_emit_ready(&mut self, emit: &dyn Fn(Value)) -> Result<()> {
        match self {
            Self::Bootstrap(t) => t.prepare_and_emit_ready(emit),
            Self::Runtime(t) => t.prepare_and_emit_ready(emit),
        }
    }

    pub(crate) fn initial_targets(&self, stop: &AtomicBool) -> Result<Option<Vec<WebTarget>>> {
        match self {
            Self::Bootstrap(t) => t.initial_targets(stop),
            Self::Runtime(t) => t.initial_targets(stop),
        }
    }

    pub(crate) fn resolve_selected_target(&self, selected: &str) -> Result<WebTarget> {
        match self {
            Self::Bootstrap(t) => t.resolve_selected_target(selected),
            Self::Runtime(t) => t.resolve_selected_target(selected),
        }
    }

    pub(crate) fn format_target_choices(&self, targets: &[WebTarget]) -> Value {
        match self {
            Self::Bootstrap(t) => t.format_target_choices(targets),
            Self::Runtime(t) => t.format_target_choices(targets),
        }
    }

    pub(crate) fn record_affinity(&mut self, target: &WebTarget) {
        match self {
            Self::Bootstrap(t) => t.record_affinity(target),
            Self::Runtime(t) => t.record_affinity(target),
        }
    }

    pub(crate) fn check_alive_or_rebind(
        &mut self,
        target: &mut WebTarget,
        reapply_on_reload: bool,
        stop: &AtomicBool,
        emit: &dyn Fn(Value),
    ) -> Result<TargetLiveness> {
        match self {
            Self::Bootstrap(t) => t.check_alive_or_rebind(target, reapply_on_reload, stop, emit),
            Self::Runtime(t) => t.check_alive_or_rebind(target, reapply_on_reload, stop, emit),
        }
    }

    pub(crate) fn apply_revision(
        &mut self,
        request_id: &str,
        target: &TargetRef,
        updates: &mut Updates,
        revision: &Revision,
    ) -> Result<Value> {
        match self {
            Self::Bootstrap(t) => updates.apply(
                &t.backend.for_submission(request_id, &revision.hash),
                target,
                revision,
            ),
            Self::Runtime(t) => {
                let res = updates.apply(t.backend.as_ref(), target, revision);
                if res.is_ok() {
                    t.note_applied(&revision.bundle_id);
                }
                res
            }
        }
    }

    pub(crate) fn source_location(&self, revision: &Revision, error: &str) -> Option<Value> {
        match self {
            Self::Bootstrap(_) => revision
                .source_location_with(error, injectra_bootstrap::is_request_frame_for_revision),
            Self::Runtime(_) => revision.source_location(error),
        }
    }

    pub(crate) fn drain_logs(&mut self, emit: &dyn Fn(Value)) {
        if let Self::Bootstrap(t) = self {
            t.drain_logs(emit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_state_dir_is_deterministic_and_scoped_by_backend_and_endpoint() {
        let root = Path::new("/tmp/injectra-cache-test");
        let a1 = runtime_state_dir_in(root, Backend::Cdp, &ResolvedEndpoint::Port(9222));
        let a2 = runtime_state_dir_in(root, Backend::Cdp, &ResolvedEndpoint::Port(9222));
        let b = runtime_state_dir_in(root, Backend::GeckoBidi, &ResolvedEndpoint::Port(9222));
        let c = runtime_state_dir_in(root, Backend::Cdp, &ResolvedEndpoint::Port(9223));
        assert_eq!(a1, a2);
        assert_ne!(a1, b);
        assert_ne!(a1, c);
        assert!(a1.starts_with(root.join("runtime-dev")));
    }

    #[test]
    fn runtime_dev_transport_enforces_exclusive_lock_and_pending_journal_fence() {
        let base = std::env::temp_dir().join(format!(
            "injectra-runtime-dev-test-{}",
            injectra_bootstrap::random_token()
        ));
        let state = base.join("state");
        let bundle_dir = base.join("bundle");
        fs::create_dir_all(&bundle_dir).unwrap();
        let manifest = bundle_dir.join("manifest.json");
        fs::write(
            &manifest,
            r#"{"version":1,"id":"runtime.dev.test","js":"page.js"}"#,
        )
        .unwrap();
        fs::write(bundle_dir.join("page.js"), "console.log('ok');").unwrap();

        let first = RuntimeDevTransport::open_with_state_dir(
            Backend::Cdp,
            ResolvedEndpoint::Port(9222),
            state.clone(),
            &manifest,
            None,
        )
        .expect("first runtime dev lock opens");

        // Concurrent dev on the same scope must fail closed on dev.lock.
        let second_err = RuntimeDevTransport::open_with_state_dir(
            Backend::Cdp,
            ResolvedEndpoint::Port(9222),
            state.clone(),
            &manifest,
            None,
        )
        .err()
        .expect("second runtime dev on same scope must fail");
        assert_eq!(second_err.kind, ErrorKind::Connection);

        // Simulate an unresolved Unknown request in Journal before releasing lock.
        first
            .journal
            .begin("req-runtime-unknown", "rev1", "t1", &json!({}))
            .unwrap();
        drop(first);

        // Next dev open without acknowledgement fails closed.
        assert!(
            RuntimeDevTransport::open_with_state_dir(
                Backend::Cdp,
                ResolvedEndpoint::Port(9222),
                state.clone(),
                &manifest,
                None,
            )
            .is_err()
        );
        // Exact acknowledgement clears pending.json and re-opens cleanly.
        let acked = RuntimeDevTransport::open_with_state_dir(
            Backend::Cdp,
            ResolvedEndpoint::Port(9222),
            state.clone(),
            &manifest,
            Some("req-runtime-unknown"),
        )
        .expect("acknowledged runtime dev opens");
        drop(acked);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn bundle_present_matches_expected_list_wire_shape() {
        let v = json!({"bundles": [{"id": "a.b"}, {"id": "c.d"}]});
        assert!(bundle_present(&v, "a.b"));
        assert!(!bundle_present(&v, "missing"));
        assert!(!bundle_present(&json!({}), "a.b"));
    }

    #[test]
    fn bootstrap_rebound_fast_fails_on_url_change_and_rebinds_on_same_url() {
        use injectra_bootstrap::{Broker, Hello, Page, Register, Report, proof, random_token};
        use std::sync::Arc;
        let broker = Arc::new(Broker::new());
        let key = random_token();
        broker.register_artifact("art", &key).unwrap();
        let hello = Hello {
            artifact: "art".into(),
            instance: "inst".into(),
            pid: 99,
            client_nonce: random_token(),
        };
        let ch = broker.challenge(hello.clone()).unwrap();
        let cp = proof(
            &key,
            "client",
            &hello.artifact,
            &hello.instance,
            hello.pid,
            &hello.client_nonce,
            &ch.server_nonce,
        )
        .unwrap();
        let reg = broker
            .authenticate(Register {
                challenge_id: ch.challenge_id,
                client_proof: cp,
            })
            .unwrap();
        let make_page = |generation: &str, url: &str| Page {
            id: "1".into(),
            generation: generation.into(),
            title: "T".into(),
            url: url.into(),
            context_kind: None,
            parent_page: None,
            frame_id: None,
            depth: None,
            name: None,
            guest_type: None,
        };
        let affinity = BootstrapAffinity {
            instance: "inst".into(),
            pid: 99,
            page: "1".into(),
            url: "https://host.test/a".into(),
        };
        let backend = BootstrapBackend::new(Arc::clone(&broker));
        let stop = AtomicBool::new(false);

        // 1. Different URL on same page -> immediate fast-fail (well below 10s timeout).
        broker
            .report(
                &reg.session,
                Report {
                    pages: vec![make_page("gen2", "https://host.test/b")],
                    receipts: vec![],
                    logs: vec![],
                },
            )
            .unwrap();
        let t0 = Instant::now();
        let missed = find_bootstrap_rebound_target_with_timeout(
            &backend,
            &broker,
            &affinity,
            &stop,
            Duration::from_secs(10),
        )
        .unwrap();
        assert!(missed.is_none());
        assert!(t0.elapsed() < Duration::from_secs(2));

        // 2. Identical URL with fresh generation -> rebinds cleanly.
        broker
            .report(
                &reg.session,
                Report {
                    pages: vec![make_page("gen3", "https://host.test/a")],
                    receipts: vec![],
                    logs: vec![],
                },
            )
            .unwrap();
        let rebound = find_bootstrap_rebound_target_with_timeout(
            &backend,
            &broker,
            &affinity,
            &stop,
            Duration::from_secs(2),
        )
        .unwrap();
        assert!(rebound.is_some());
    }
}
