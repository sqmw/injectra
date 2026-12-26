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

#[cfg(unix)]
async fn wait_unix_signal(sig: &mut Option<tokio::signal::unix::Signal>) {
    if let Some(s) = sig.as_mut()
        && s.recv().await.is_some()
    {
        return;
    }
    std::future::pending::<()>().await;
}

#[cfg(windows)]
async fn wait_win_ctrl_c(sig: &mut Option<tokio::signal::windows::CtrlC>) {
    if let Some(s) = sig.as_mut()
        && s.recv().await.is_some()
    {
        return;
    }
    std::future::pending::<()>().await;
}

#[cfg(windows)]
async fn wait_win_ctrl_break(sig: &mut Option<tokio::signal::windows::CtrlBreak>) {
    if let Some(s) = sig.as_mut()
        && s.recv().await.is_some()
    {
        return;
    }
    std::future::pending::<()>().await;
}

#[cfg(windows)]
async fn wait_win_ctrl_close(sig: &mut Option<tokio::signal::windows::CtrlClose>) {
    if let Some(s) = sig.as_mut()
        && s.recv().await.is_some()
    {
        return;
    }
    std::future::pending::<()>().await;
}

/// Run a synchronous operation while a dedicated OS thread listens for graceful
/// shutdown signals (`SIGINT`/`SIGTERM` on Unix; `CTRL_C`/`CTRL_BREAK`/`CTRL_CLOSE`
/// on Windows) and flips the shared stop flag without entering a Tokio runtime on
/// the caller thread. A second termination signal during teardown forces immediate exit.
pub(crate) fn with_shutdown_flag<T>(work: impl FnOnce(&AtomicBool) -> Result<T>) -> Result<T> {
    let stop = Arc::new(AtomicBool::new(false));
    let signal_flag = stop.clone();
    let (done_tx, mut done_rx) = tokio::sync::oneshot::channel::<()>();
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let handle = std::thread::Builder::new()
        .name("injectra-shutdown".into())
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
                {
                    use tokio::signal::unix::{SignalKind, signal};
                    let mut sigint = signal(SignalKind::interrupt()).ok();
                    let mut sigterm = signal(SignalKind::terminate()).ok();
                    let _ = ready_tx.send(());
                    if sigint.is_none() && sigterm.is_none() {
                        let _ = done_rx.await;
                        return;
                    }
                    let triggered = tokio::select! {
                        _ = wait_unix_signal(&mut sigint) => true,
                        _ = wait_unix_signal(&mut sigterm) => true,
                        _ = &mut done_rx => false,
                    };
                    if triggered {
                        signal_flag.store(true, Ordering::Release);
                        // Keep listening until `work` finishes teardown; a 2nd signal forces exit
                        // because Tokio's Unix `signal_hook_registry` never resets `SIG_DFL`.
                        tokio::select! {
                            _ = wait_unix_signal(&mut sigint) => std::process::exit(130),
                            _ = wait_unix_signal(&mut sigterm) => std::process::exit(143),
                            _ = &mut done_rx => {}
                        }
                    }
                }
                #[cfg(windows)]
                {
                    let mut ctrl_c = tokio::signal::windows::ctrl_c().ok();
                    let mut ctrl_break = tokio::signal::windows::ctrl_break().ok();
                    // Keep `ctrl_close` alive through drain so closing the console retains Windows's ~5s grace window.
                    let mut ctrl_close = tokio::signal::windows::ctrl_close().ok();
                    let _ = ready_tx.send(());
                    if ctrl_c.is_none() && ctrl_break.is_none() && ctrl_close.is_none() {
                        let _ = done_rx.await;
                        return;
                    }
                    let triggered = tokio::select! {
                        _ = wait_win_ctrl_c(&mut ctrl_c) => true,
                        _ = wait_win_ctrl_break(&mut ctrl_break) => true,
                        _ = wait_win_ctrl_close(&mut ctrl_close) => true,
                        _ = &mut done_rx => false,
                    };
                    if triggered {
                        signal_flag.store(true, Ordering::Release);
                        let _keep_close = ctrl_close;
                        tokio::select! {
                            _ = wait_win_ctrl_c(&mut ctrl_c) => std::process::exit(130),
                            _ = wait_win_ctrl_break(&mut ctrl_break) => std::process::exit(130),
                            _ = &mut done_rx => {}
                        }
                    }
                }
                #[cfg(not(any(unix, windows)))]
                {
                    let _ = ready_tx.send(());
                    tokio::select! {
                        _ = tokio::signal::ctrl_c() => {
                            signal_flag.store(true, Ordering::Release);
                        }
                        _ = &mut done_rx => {}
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

    #[test]
    fn with_shutdown_flag_exits_cleanly_without_signal() {
        let saw_stop = with_shutdown_flag(|stop| Ok(stop.load(Ordering::Acquire))).unwrap();
        assert!(!saw_stop);
    }

    #[cfg(unix)]
    #[test]
    fn with_shutdown_flag_handles_sigint_and_sigterm_and_none_branch() {
        use std::sync::Mutex;
        static LOCK: Mutex<()> = Mutex::new(());
        let _guard = LOCK.lock().unwrap();

        // Verify wait_unix_signal(None) stays pending and does not trigger false stop.
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let mut none_sig: Option<tokio::signal::unix::Signal> = None;
            let (tx, rx) = tokio::sync::oneshot::channel::<()>();
            let _ = tx.send(());
            let triggered = tokio::select! {
                _ = wait_unix_signal(&mut none_sig) => true,
                _ = rx => false,
            };
            assert!(!triggered);
        });

        for sig in [libc::SIGINT, libc::SIGTERM] {
            let flipped = with_shutdown_flag(|stop| {
                let sender = std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(30));
                    unsafe {
                        libc::raise(sig);
                    }
                });
                let deadline = std::time::Instant::now() + Duration::from_secs(2);
                while !stop.load(Ordering::Acquire) && std::time::Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(10));
                }
                let _ = sender.join();
                Ok(stop.load(Ordering::Acquire))
            })
            .unwrap();
            assert!(flipped, "signal {sig} must set shutdown stop flag");
        }
    }
}
