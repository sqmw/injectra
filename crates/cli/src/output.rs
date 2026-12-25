use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use serde_json::{Value, json};
use std::{
    ffi::OsStr,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

pub(crate) fn has_machine_flag<I, T>(args: I) -> bool
where
    I: IntoIterator<Item = T>,
    T: AsRef<OsStr>,
{
    args.into_iter()
        .skip(1)
        .take_while(|arg| arg.as_ref() != "--")
        .any(|arg| arg.as_ref() == "--machine")
}

pub(crate) fn machine_exit_code(certainty: Certainty) -> ExitCode {
    match certainty {
        Certainty::NotExecuted => ExitCode::from(3),
        Certainty::Executed => ExitCode::from(4),
        Certainty::Unknown => ExitCode::from(5),
    }
}

pub(crate) fn machine_error_envelope(
    kind: ErrorKind,
    phase: Phase,
    certainty: Certainty,
    message: &str,
    causes: Vec<String>,
) -> Value {
    json!({
        "ok": false,
        "error": {
            "kind": kind.as_str(),
            "phase": phase.as_str(),
            "certainty": certainty.as_str(),
            "message": message,
            "causes": causes,
        }
    })
}

pub(crate) fn machine_ok_envelope(data: Value) -> Value {
    json!({ "ok": true, "data": data })
}

pub(crate) fn format_machine_error(error: &Error) -> Value {
    machine_error_envelope(
        error.kind,
        error.phase,
        error.certainty,
        &error.to_string(),
        error.causes(),
    )
}

pub(crate) fn print_single_line(value: &Value) {
    println!(
        "{}",
        serde_json::to_string(value).expect("JSON value serializes")
    );
}

/// Run a synchronous operation while a dedicated OS thread listens for Ctrl-C
/// and flips the shared stop flag without entering a Tokio runtime on the caller thread.
pub(crate) fn with_ctrl_c_flag<T>(work: impl FnOnce(&AtomicBool) -> Result<T>) -> Result<T> {
    let stop = Arc::new(AtomicBool::new(false));
    let signal_flag = stop.clone();
    let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let handle = std::thread::Builder::new()
        .name("injectra-ctrl-c".into())
        .spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                let _ = ready_tx.send(());
                return;
            };
            rt.block_on(async move {
                #[cfg(unix)]
                let mut sig =
                    tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt()).ok();
                #[cfg(windows)]
                let mut sig = tokio::signal::windows::ctrl_c().ok();
                let _ = ready_tx.send(());
                #[cfg(any(unix, windows))]
                if let Some(ref mut s) = sig {
                    tokio::select! {
                        _ = s.recv() => {
                            signal_flag.store(true, Ordering::Relaxed);
                        }
                        _ = done_rx => {}
                    }
                }
                #[cfg(not(any(unix, windows)))]
                {
                    tokio::select! {
                        _ = tokio::signal::ctrl_c() => {
                            signal_flag.store(true, Ordering::Relaxed);
                        }
                        _ = done_rx => {}
                    }
                }
            });
            rt.shutdown_timeout(Duration::from_millis(100));
        })?;
    let _ = ready_rx.recv();
    let result = work(&stop);
    let _ = done_tx.send(());
    let _ = handle.join();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_machine_flag_ignores_binary_name_and_double_dash_tail() {
        assert!(has_machine_flag(["injectra", "--machine", "targets"]));
        assert!(has_machine_flag(["injectra", "targets", "--machine"]));
        assert!(!has_machine_flag(["--machine", "targets"]));
        assert!(!has_machine_flag(["injectra", "eval", "--", "--machine"]));
    }

    #[test]
    fn machine_exit_codes_and_envelopes_preserve_certainty_and_causes() {
        assert_eq!(machine_exit_code(Certainty::NotExecuted), ExitCode::from(3));
        assert_eq!(machine_exit_code(Certainty::Executed), ExitCode::from(4));
        assert_eq!(machine_exit_code(Certainty::Unknown), ExitCode::from(5));

        let ok = machine_ok_envelope(json!({"bundles": []}));
        assert_eq!(ok["ok"], json!(true));
        assert_eq!(ok["data"], json!({"bundles": []}));

        let err = Error::new(
            ErrorKind::Timeout,
            Phase::Execute,
            Certainty::Unknown,
            "timed out waiting for reply",
        )
        .caused_by(std::io::Error::other("read timed out"));
        let envelope = format_machine_error(&err);
        assert_eq!(envelope["ok"], json!(false));
        assert_eq!(envelope["error"]["kind"], json!("Timeout"));
        assert_eq!(envelope["error"]["phase"], json!("Execute"));
        assert_eq!(envelope["error"]["certainty"], json!("Unknown"));
        assert_eq!(
            envelope["error"]["message"],
            json!("timed out waiting for reply")
        );
        assert_eq!(envelope["error"]["causes"], json!(["read timed out"]));
    }
}
