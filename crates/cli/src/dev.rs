//! Foreground CLI assembly: bridge, owned app, source polling and compact receipts.
use crate::output;
use injectra_application::dev::{Revision, Updates};
use injectra_bootstrap::{BootstrapBackend, BootstrapHost, Broker};
use injectra_core::{Certainty, Error, ErrorKind, Result};
use injectra_preparation::PreparedArtifact;
use injectra_web::WebBackend;
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, IsTerminal, Write},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

pub(crate) mod journal;
use journal::Journal;

fn emit(value: Value) {
    println!("{value}");
}

#[derive(Clone, Debug)]
struct ReloadAffinity {
    instance: String,
    pid: u32,
    page: String,
    url: String,
}

pub(crate) fn run(
    artifact: &Path,
    bundle: &Path,
    selected: Option<&str>,
    acknowledgement: Option<&str>,
    reapply_on_reload: bool,
) -> Result<Value> {
    let artifact = PreparedArtifact::load(artifact)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(artifact.root().join("dev.lock"))?;
    fs2::FileExt::try_lock_exclusive(&lock).map_err(|_| {
        Error::prepare(
            ErrorKind::Connection,
            "Another dev command owns this artifact",
        )
    })?;
    let journal = Journal::open(artifact.root(), acknowledgement)?;
    // Validate source before starting an app, but tolerate later temporary editor saves.
    Revision::load(bundle)?;
    let address = artifact
        .controller_origin
        .trim_start_matches("http://")
        .trim_end_matches('/');
    let host = BootstrapHost::start(address, &artifact.id, &artifact.bridge_key()?)?;
    let broker = host.broker();
    let result = output::with_ctrl_c_flag(|stop| {
        watch(
            &artifact,
            bundle,
            selected,
            &broker,
            &journal,
            stop,
            reapply_on_reload,
        )
    });
    // Drop host strictly before releasing `dev.lock` so the TCP port is closed cleanly first.
    drop(host);
    drop(lock);
    result
}

fn find_rebound_target(
    backend: &BootstrapBackend,
    broker: &Broker,
    affinity: &ReloadAffinity,
    stop: &AtomicBool,
) -> Result<Option<injectra_web::WebTarget>> {
    let deadline = Instant::now() + Duration::from_secs(5);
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
        thread::sleep(Duration::from_millis(100));
    }
    Ok(None)
}

fn watch(
    artifact: &PreparedArtifact,
    bundle: &Path,
    selected: Option<&str>,
    broker: &Arc<Broker>,
    journal: &Journal,
    stop: &AtomicBool,
    reapply_on_reload: bool,
) -> Result<Value> {
    let pid = injectra_preparation::launch(artifact)?;
    emit(json!({"event":"dev-ready","pid":pid,"artifact":artifact.artifact_file}));
    let backend = BootstrapBackend::new(broker.clone());
    let start = Instant::now();
    let targets = loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(json!({"event":"dev-stopped"}));
        }
        let targets = backend.targets()?;
        if !targets.is_empty() {
            break targets;
        }
        if start.elapsed() > Duration::from_secs(30) {
            return Err(Error::prepare(
                ErrorKind::Connection,
                format!(
                    "No dev page connected; inspect {}",
                    artifact.root().join("process.log").display()
                ),
            ));
        }
        thread::sleep(Duration::from_millis(150));
    };
    let mut target = if let Some(id) = selected {
        backend
            .targets_with_frames()?
            .into_iter()
            .find(|t| {
                t.reference.key() == id
                    || broker
                        .targets()
                        .iter()
                        .any(|p| p.id == t.reference.key() && p.page == id && p.pid == pid)
            })
            .ok_or_else(|| {
                Error::prepare(
                    ErrorKind::TargetNotFound,
                    "Specified target is not connected",
                )
            })?
    } else if targets.len() == 1 {
        targets.into_iter().next().unwrap()
    } else {
        emit(
            json!({"event":"targets","targets":targets.iter().map(|t|json!({"id":broker.targets().iter().find(|p|p.id==t.reference.key()).map(|p|p.page.clone()),"title":t.title,"url":t.url})).collect::<Vec<_>>()}),
        );
        if !io::stdin().is_terminal() {
            return Err(Error::prepare(
                ErrorKind::AmbiguousTarget,
                "Multiple pages; provide --target from the target list",
            ));
        }
        for (i, t) in targets.iter().enumerate() {
            eprintln!("{}: {}  {}", i + 1, t.title, t.url);
        }
        eprint!("Target number: ");
        io::stderr().flush()?;
        let input;
        let (sender, receiver) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let mut line = String::new();
            let result = io::stdin().read_line(&mut line).map(|_| line);
            let _ = sender.send(result);
        });
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(json!({"event":"dev-stopped"}));
            }
            match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(result) => {
                    input = result?;
                    break;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return Err("Target selection input closed".into()),
            }
        }
        let index = input
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|i| *i > 0 && *i <= targets.len())
            .ok_or("Invalid target number")?;
        targets.into_iter().nth(index - 1).unwrap()
    };
    let affinity = broker
        .targets()
        .into_iter()
        .find(|p| p.id == target.reference.key())
        .map(|p| ReloadAffinity {
            instance: p.instance,
            pid: p.pid,
            page: p.page,
            url: p.url,
        });
    emit(json!({"event":"target-selected","target":target.reference.key(),"title":target.title}));
    let mut updates = Updates::default();
    let mut candidate = None;
    let mut last_error = String::new();
    let mut sequence = 0;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(json!({"event":"dev-stopped"}));
        }
        if !backend
            .targets_with_frames()?
            .iter()
            .any(|t| t.reference == target.reference)
        {
            if reapply_on_reload
                && let Some(ref aff) = affinity
                && let Some(rebound) = find_rebound_target(&backend, broker, aff, stop)?
            {
                target = rebound;
                updates = Updates::default();
                candidate = None;
                emit(json!({
                    "event": "target-rebound",
                    "target": target.reference.key(),
                    "page": aff.page,
                    "url": target.url,
                }));
                continue;
            }
            if stop.load(Ordering::Relaxed) {
                return Ok(json!({"event":"dev-stopped"}));
            }
            return Err(Error::prepare(
                ErrorKind::TargetNotFound,
                "Selected page closed or changed; run dev again to select its current page",
            ));
        }
        match Revision::load(bundle) {
            Err(error) => {
                let message = error.to_string();
                if message != last_error {
                    emit(json!({"event":"source-error","error":message,"certainty":"NotExecuted"}));
                    last_error = message;
                }
                candidate = None;
            }
            Ok(revision) => {
                last_error.clear();
                if updates.changed(&revision) && candidate.as_ref() == Some(&revision.hash) {
                    let request = injectra_bootstrap::random_token();
                    journal.begin(
                        &request,
                        &revision.hash,
                        target.reference.key(),
                        &revision.files,
                    )?;
                    let result = updates.apply(
                        &backend.for_submission(&request, &revision.hash),
                        &target.reference,
                        &revision,
                    );
                    let certainty = match &result {
                        Ok(_) => Certainty::Executed,
                        Err(e) => e.certainty,
                    };
                    let receipt = json!({"event":"execution","request_id":request,"version":revision.hash,"target":target.reference.key(),"files":revision.files,"location":result.as_ref().err().and_then(|e|revision.source_location_with(&e.to_string(), injectra_bootstrap::is_request_frame_for_revision)),"certainty":certainty.as_str(),"result":result.as_ref().ok(),"error":result.as_ref().err().map(ToString::to_string)});
                    journal.complete(&receipt, certainty)?;
                    emit(receipt);
                    if certainty == Certainty::Unknown {
                        return Err(Error::new(
                            ErrorKind::Protocol,
                            injectra_core::Phase::Execute,
                            Certainty::Unknown,
                            "Execution result unknown; automatic updates stopped. Review effects, then explicitly use --acknowledge-unknown <request_id> for a new attempt",
                        ));
                    }
                }
                candidate = Some(revision.hash);
            }
        }
        for event in broker.events(sequence) {
            sequence = event.sequence;
            if event.kind == "console" {
                emit(json!({"event":"log","data":event.data}));
            }
        }
        thread::sleep(Duration::from_millis(200));
    }
}
