//! Foreground CLI assembly: unified dev loop over Bootstrap artifacts or live runtime backends.
use crate::{args::DevEndpoint, output};
use injectra_application::dev::{Revision, Updates};
use injectra_core::{Certainty, Error, ErrorKind, Result};
use serde_json::{Value, json};
use std::{
    io::{self, IsTerminal, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

pub(crate) mod journal;
mod transport;

use transport::{DevTransport, TargetLiveness};

fn emit(value: Value) {
    println!("{value}");
}

pub(crate) fn run(
    endpoint: DevEndpoint,
    bundle: &Path,
    selected: Option<&str>,
    acknowledgement: Option<&str>,
    reapply_on_reload: bool,
) -> Result<Value> {
    output::with_shutdown_flag(|stop| {
        let mut transport = DevTransport::open(endpoint, bundle, acknowledgement)?;
        let result = watch(&mut transport, bundle, selected, stop, reapply_on_reload);
        // Explicitly drop transport (closing any bridge port / BiDi session before releasing `dev.lock`)
        // while the shutdown signal thread remains alive for 2nd-signal force-exit protection.
        drop(transport);
        result
    })
}

fn watch(
    transport: &mut DevTransport,
    bundle: &Path,
    selected: Option<&str>,
    stop: &AtomicBool,
    reapply_on_reload: bool,
) -> Result<Value> {
    if stop.load(Ordering::Acquire) {
        return Ok(json!({"event":"dev-stopped"}));
    }
    transport.prepare_and_emit_ready(&emit)?;
    let Some(targets) = transport.initial_targets(stop)? else {
        return Ok(json!({"event":"dev-stopped"}));
    };
    let mut target = if let Some(id) = selected {
        transport.resolve_selected_target(id)?
    } else if targets.len() == 1 {
        targets.into_iter().next().unwrap()
    } else {
        emit(json!({
            "event": "targets",
            "targets": transport.format_target_choices(&targets),
        }));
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
    transport.record_affinity(&target);
    emit(json!({"event":"target-selected","target":target.reference.key(),"title":target.title}));
    let mut updates = Updates::default();
    let mut candidate = None;
    let mut last_error = String::new();
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(json!({"event":"dev-stopped"}));
        }
        match transport.check_alive_or_rebind(&mut target, reapply_on_reload, stop, &emit)? {
            TargetLiveness::Alive => {}
            TargetLiveness::Rebound => {
                updates = Updates::default();
                candidate = None;
                continue;
            }
            TargetLiveness::Stopped => return Ok(json!({"event":"dev-stopped"})),
            TargetLiveness::Gone => {
                return Err(Error::prepare(
                    ErrorKind::TargetNotFound,
                    "Selected page closed or changed; run dev again to select its current page",
                ));
            }
        }
        if stop.load(Ordering::Acquire) {
            return Ok(json!({"event":"dev-stopped"}));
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
                    transport.journal().begin(
                        &request,
                        &revision.hash,
                        target.reference.key(),
                        &revision.files,
                    )?;
                    let result = transport.apply_revision(
                        &request,
                        &target.reference,
                        &mut updates,
                        &revision,
                    );
                    let certainty = match &result {
                        Ok(_) => Certainty::Executed,
                        Err(e) => e.certainty,
                    };
                    let location = result
                        .as_ref()
                        .err()
                        .and_then(|e| transport.source_location(&revision, &e.to_string()));
                    let receipt = json!({
                        "event": "execution",
                        "request_id": request,
                        "version": revision.hash,
                        "target": target.reference.key(),
                        "files": revision.files,
                        "location": location,
                        "certainty": certainty.as_str(),
                        "result": result.as_ref().ok(),
                        "error": result.as_ref().err().map(ToString::to_string),
                    });
                    transport.journal().complete(&receipt, certainty)?;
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
        transport.drain_logs(&emit);
        thread::sleep(Duration::from_millis(200));
    }
}
