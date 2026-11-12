mod execution;
mod export;
mod source;

use crate::{
    actor::{BackendActor, ConnectRequest, Target},
    artifacts::{ArtifactPort, ArtifactProjection, ExportRequest, ReadonlySource},
    endpoint::EndpointRecord,
    error::{ApiError, Result},
    history::History,
    model::{Run, Startup, attribution, target_identity},
    security::BrowserAuth,
};
use injectra_bootstrap::Broker;
use injectra_workspace::{
    ExecutionCertainty, ExecutionLedger, ExecutionOutcome, SaveOutcome, Snapshot, Workspace,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};
use tokio::sync::broadcast;

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    mutex
        .lock()
        .map_err(|_| ApiError::unknown("Studio state lock poisoned"))
}
struct Sources {
    root: PathBuf,
    workspace: Option<Workspace>,
}
struct Model {
    workspace: Value,
    files: Vec<Value>,
    revision: Option<String>,
    startup_present: bool,
    targets: Vec<Target>,
    actor: Option<BackendActor>,
    connection: u64,
    ledger: ExecutionLedger,
    runs: BTreeMap<String, Run>,
    startup: Startup,
    artifact: Option<Value>,
    readonly: BTreeMap<String, ReadonlySource>,
    artifact_capabilities: Vec<String>,
    last_error: Option<ApiError>,
}
pub struct StudioState {
    sources: Mutex<Sources>,
    model: Mutex<Model>,
    pub cache: PathBuf,
    pub endpoint: EndpointRecord,
    pub auth: Arc<BrowserAuth>,
    pub broker: Arc<Broker>,
    pub events: broadcast::Sender<Value>,
    pub history: History,
    pub artifacts: Option<Arc<dyn ArtifactPort>>,
}
impl StudioState {
    pub fn new(
        root: &Path,
        cache: PathBuf,
        endpoint: EndpointRecord,
        directory: PathBuf,
        broker: Arc<Broker>,
        artifacts: Option<Arc<dyn ArtifactPort>>,
    ) -> Result<Arc<Self>> {
        fs::create_dir_all(root)?;
        let root = root.canonicalize()?;
        let workspace = if fs::read_dir(&root)?.next().is_none() {
            None
        } else {
            Some(Workspace::open(&root)?)
        };
        let history = History::new(directory.join("runs"));
        let runs = history
            .load()?
            .into_iter()
            .map(|r| (r.request_id.clone(), r))
            .collect();
        let auth = Arc::new(BrowserAuth::new(endpoint.token.clone(), endpoint.origin())?);
        let (events, _) = broadcast::channel(128);
        let state = Arc::new(Self {
            sources: Mutex::new(Sources { root, workspace }),
            model: Mutex::new(Model {
                workspace: Value::Null,
                files: vec![],
                revision: None,
                startup_present: false,
                targets: vec![],
                actor: None,
                connection: 0,
                ledger: ExecutionLedger::default(),
                runs,
                startup: Startup::default(),
                artifact: None,
                readonly: BTreeMap::new(),
                artifact_capabilities: vec![],
                last_error: None,
            }),
            cache,
            endpoint,
            auth,
            broker,
            events,
            history,
            artifacts,
        });
        state.refresh_sources()?;
        state.refresh_artifact()?;
        Ok(state)
    }
    pub fn snapshot(&self) -> Result<Snapshot> {
        let sources = lock(&self.sources)?;
        let workspace = sources
            .workspace
            .as_ref()
            .ok_or_else(|| ApiError::conflict("Create or import this empty workspace first"))?;
        Ok(workspace.snapshot(&self.cache)?)
    }
    pub fn refresh_sources(&self) -> Result<bool> {
        let sources = lock(&self.sources)?;
        let (snapshot, files) = match &sources.workspace {
            Some(w) => {
                let s = w.snapshot(&self.cache)?;
                let f = s
                    .files
                    .iter()
                    .map(|file| {
                        let mut v = serde_json::to_value(file).expect("file serializes");
                        v["relative_path"] = json!(file.path);
                        v["path"] = json!(format!("user:{}", file.path));
                        v
                    })
                    .collect::<Vec<_>>();
                (Some(s), f)
            }
            None => (None, vec![]),
        };
        let mut model = lock(&self.model)?;
        let revision = snapshot.as_ref().map(|s| s.revision.clone());
        let changed = model.revision != revision || model.files != files;
        model.workspace = json!({"id":snapshot.as_ref().map(|s|s.workspace_id.as_str()),"root":sources.root,"revision":revision});
        model.files = files;
        model.revision = revision.clone();
        model.startup_present = snapshot.as_ref().is_some_and(|s| s.startup.is_some());
        model.startup.saved_revision = if model.startup_present {
            revision
        } else {
            None
        };
        Self::startup_state(&mut model);
        model.last_error = None;
        Ok(changed)
    }
    fn startup_state(model: &mut Model) {
        let configured = model.startup_present;
        let applied = model.startup.applied_revision.is_some();
        model.startup.pending_restart = model.startup.saved_revision
            != model.startup.applied_revision
            && (configured || applied);
        if model.startup.status != "failed" {
            model.startup.status = if model.startup.pending_restart {
                "pending_restart"
            } else if applied {
                "executed"
            } else {
                "not_configured"
            }
            .into();
        }
    }
    pub fn refresh_artifact(&self) -> Result<()> {
        let projection = match &self.artifacts {
            Some(a) => a.projection()?,
            None => ArtifactProjection::default(),
        };
        let mut model = lock(&self.model)?;
        if model.artifact.as_ref().and_then(|a| a.get("id"))
            != projection.artifact.as_ref().and_then(|a| a.get("id"))
        {
            model.startup.applied_revision = None;
            model.startup.artifact = None;
            model.startup.instance = None;
            model.startup.error = None;
            model.startup.status.clear();
            Self::startup_state(&mut model);
        }
        model.artifact = projection.artifact;
        model.readonly = projection
            .files
            .into_iter()
            .map(|f| (f.path.clone(), f))
            .collect();
        model.artifact_capabilities = projection.capabilities;
        Ok(())
    }
    pub fn state(&self) -> Result<Value> {
        let model = lock(&self.model)?;
        let mut files = model.files.clone();
        files.extend(
            model
                .readonly
                .values()
                .map(|v| serde_json::to_value(v).expect("source serializes")),
        );
        let targets = model
            .targets
            .iter()
            .map(|target| {
                let mut v = serde_json::to_value(target).expect("target serializes");
                v["applied_revision"] =
                    json!(model.ledger.applied_revision(&target_identity(target)));
                v
            })
            .collect::<Vec<_>>();
        let mut runs = model.runs.values().cloned().collect::<Vec<_>>();
        runs.sort_by_key(|r| r.created_at);
        let total = runs.len();
        if total > 200 {
            runs.drain(..total - 200);
        }
        let mut capabilities = model.artifact_capabilities.clone();
        if model.revision.is_none() {
            capabilities.push("workspace.import".into());
        }
        Ok(
            json!({"workspace":model.workspace,"files":files,"targets":targets,"runs":runs,"runs_total":total,"artifact":model.artifact,"startup":model.startup,"capabilities":capabilities,"last_error":model.last_error}),
        )
    }
    pub fn publish(&self) {
        if let Ok(state) = self.state() {
            let _ = self.events.send(json!({"type":"state","state":state}));
        }
    }
    pub fn log(&self, level: &str, message: &str, origin: &str) {
        let _ = self
            .events
            .send(json!({"type":"log","level":level,"message":message,"origin":origin}));
    }
    pub async fn connect(self: &Arc<Self>, spec: ConnectRequest) -> Result<Value> {
        let broker = self.broker.clone();
        let actor = tokio::task::spawn_blocking(move || BackendActor::connect(spec, broker))
            .await
            .map_err(|_| ApiError::unknown("Backend initialization task failed"))??;
        let targets = actor.targets().await?;
        let epoch = {
            let mut model = lock(&self.model)?;
            for target in model.targets.clone() {
                model.ledger.invalidate(&target_identity(&target))?;
            }
            Self::sync_runs(&mut model, &self.history)?;
            model.connection += 1;
            model.actor = Some(actor.clone());
            model.targets = targets;
            model.connection
        };
        self.publish();
        let state = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                if lock(&state.model).map_or(true, |m| m.connection != epoch) {
                    break;
                }
                match actor.targets().await {
                    Ok(targets) => {
                        let mut m = match lock(&state.model) {
                            Ok(m) => m,
                            Err(_) => break,
                        };
                        if m.connection != epoch {
                            break;
                        }
                        for old in m.targets.clone() {
                            if !targets.iter().any(|t| t.id == old.id) {
                                let _ = m.ledger.invalidate(&target_identity(&old));
                            }
                        }
                        m.targets = targets;
                        let _ = Self::sync_runs(&mut m, &state.history);
                        drop(m);
                        state.publish();
                    }
                    Err(error) => {
                        let mut m = match lock(&state.model) {
                            Ok(m) => m,
                            Err(_) => break,
                        };
                        if m.connection != epoch {
                            break;
                        }
                        for target in m.targets.clone() {
                            let _ = m.ledger.invalidate(&target_identity(&target));
                        }
                        m.targets.clear();
                        m.last_error = Some(error);
                        let _ = Self::sync_runs(&mut m, &state.history);
                        drop(m);
                        state.publish();
                    }
                }
            }
        });
        self.state()
    }
    pub async fn reload(&self, target: String, generation: Option<String>) -> Result<Value> {
        let actor = {
            let m = lock(&self.model)?;
            let view = m
                .targets
                .iter()
                .find(|v| v.id == target)
                .ok_or_else(ApiError::stale)?;
            if !view.capabilities.iter().any(|c| c == "web.page.reload") {
                return Err(ApiError::unsupported("Reload is unavailable"));
            }
            m.actor.clone().ok_or_else(ApiError::stale)?
        };
        actor.reload(target, generation).await
    }
    pub fn shutdown(&self) -> Result<()> {
        let mut m = lock(&self.model)?;
        for target in m.targets.clone() {
            m.ledger.invalidate(&target_identity(&target))?;
        }
        Self::sync_runs(&mut m, &self.history)?;
        m.connection += 1;
        m.actor = None;
        m.targets.clear();
        drop(m);
        let _ = self.events.send(json!({"type":"closing"}));
        Ok(())
    }
    pub fn observe_bootstrap(&self, after: u64) -> u64 {
        let mut sequence = after;
        for event in self.broker.events(after) {
            sequence = sequence.max(event.sequence);
            if event.kind == "startup" {
                if let Ok(mut m) = lock(&self.model) {
                    if m.artifact
                        .as_ref()
                        .and_then(|a| a.get("id"))
                        .and_then(Value::as_str)
                        != Some(event.artifact.as_str())
                    {
                        continue;
                    }
                    let status = event
                        .data
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown");
                    m.startup.status = status.into();
                    m.startup.artifact = Some(event.artifact.clone());
                    m.startup.instance = Some(event.instance.clone());
                    m.startup.error = event
                        .data
                        .get("error")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    m.startup.applied_revision = if status == "executed" {
                        event
                            .data
                            .get("revision")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    } else {
                        None
                    };
                    Self::startup_state(&mut m);
                }
                self.publish();
            } else if event.kind == "console" {
                let mapping = lock(&self.model)
                    .ok()
                    .and_then(|m| {
                        let revision = event.data.get("revision")?.as_str()?;
                        let source = event.data.get("user_source")?.as_str()?;
                        let line = event.data.get("line")?.as_u64()?;
                        let request_id = event.data.get("request_id")?.as_str()?;
                        let run = m.runs.get(request_id)?;
                        if run.revision != revision
                            || event.generation.as_deref() != Some(run.generation.as_str())
                        {
                            return None;
                        }
                        attribution(&format!("{source}:{line}"), &run.source_mappings)
                    })
                    .unwrap_or(json!({"origin":"unknown"}));
                let _=self.events.send(json!({"type":"log","level":event.data["level"],"message":event.data["message"],"origin":mapping["origin"],"source":mapping,"revision":event.data["revision"],"bridge_request_id":event.data["request_id"],"artifact":event.artifact,"instance":event.instance,"page":event.page,"generation":event.generation}));
            }
        }
        sequence
    }
}
