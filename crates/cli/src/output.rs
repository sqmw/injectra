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

/// Run a synchronous operation while a single-thread Tokio runtime listens for Ctrl-C
/// and flips the shared stop flag.
pub(crate) fn with_ctrl_c_flag<T>(work: impl FnOnce(&AtomicBool) -> Result<T>) -> Result<T> {
    let stop = Arc::new(AtomicBool::new(false));
    let signal = stop.clone();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        signal.store(true, Ordering::Relaxed);
    });
    let _guard = rt.enter();
    let result = work(&stop);
    rt.shutdown_timeout(Duration::from_millis(100));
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
