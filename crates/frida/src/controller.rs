//! Controller-side helper execution. This host OS is independent of the target device.
use crate::{requests::Request, resources, response};
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use serde_json::Value;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
pub(crate) fn ensure_supported() -> Result<()> {
    if !cfg!(target_os = "macos") {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "The local macOS Gadget controller is currently supported on macOS; Windows targets use attach-v8 or prepare/dev",
        ));
    }
    Ok(())
}
pub(crate) fn ensure_windows_supported() -> Result<()> {
    if !(cfg!(target_os = "windows") && (cfg!(target_arch = "x86_64") || cfg!(target_arch = "x86")))
    {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Windows MSVC V8 attach requires a Windows x64/x86 host",
        ));
    }
    Ok(())
}
pub(crate) fn ensure_windows_x64_supported() -> Result<()> {
    if !cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Windows WebView2 COM backend requires a Windows x64 host",
        ));
    }
    Ok(())
}
pub(crate) fn invoke(root: PathBuf, request: Value) -> Result<Value> {
    invoke_with(
        root,
        "main.py",
        request,
        Duration::from_secs(25),
        Certainty::Unknown,
    )
}

pub(crate) fn invoke_with(
    root: PathBuf,
    entry: &str,
    request: Value,
    timeout: Duration,
    timeout_certainty: Certainty,
) -> Result<Value> {
    let cache = resources::cache()?;
    let python = std::env::var_os("INJECTRA_FRIDA_PYTHON")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if cfg!(windows) {
                cache.join("frida/venv/Scripts/python.exe")
            } else {
                cache.join("frida/venv/bin/python3")
            }
        });
    if !python.is_file() {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Optional Frida environment missing; run make setup-frida or set INJECTRA_FRIDA_PYTHON",
        ));
    }
    let mut run = Request::create(&cache.join("frida/requests"))?;
    let result = execute(
        &mut run,
        &python,
        &root.join(entry),
        request,
        timeout,
        timeout_certainty,
    );
    run.finish(result)
}

fn execute(
    run: &mut Request,
    python: &Path,
    entry: &Path,
    request: Value,
    timeout: Duration,
    timeout_certainty: Certainty,
) -> Result<Value> {
    let input = run.path().join("request.json");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&input)?;
    file.write_all(
        serde_json::to_string(&request)
            .expect("request serializes")
            .as_bytes(),
    )?;
    drop(file);
    let output = run.path().join("response.json");
    let mut child = Command::new(python)
        .arg("-B")
        .arg(entry.with_file_name("request_runner.py"))
        .arg(entry)
        .arg(&input)
        .stdin(Stdio::null())
        .stdout(fs::File::create(&output)?)
        .stderr(fs::File::create(run.path().join("diagnostic.log"))?)
        .spawn()
        .map_err(|e| {
            Error::prepare(
                ErrorKind::Connection,
                format!("Cannot start Frida helper: {e}"),
            )
        })?;
    run.started();
    let deadline = Instant::now() + timeout;
    loop {
        let error = match child.try_wait() {
            Ok(Some(status)) => {
                run.exited(status.success());
                break;
            }
            Ok(None) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(20));
                continue;
            }
            Ok(None) => Error::new(
                ErrorKind::Timeout,
                Phase::Execute,
                timeout_certainty,
                "Frida helper deadline; no replay or forced unload",
            ),
            Err(e) => uncertain_io(e, timeout_certainty),
        };
        // Library clients may outlive a deadline. Reap a late exit without
        // terminating a worker or blocking the caller. The runner, not this
        // thread, records completion even if the caller exits first.
        if let Err(e) = thread::Builder::new()
            .name("helper-wait".into())
            .spawn(move || {
                let _ = child.wait();
            })
        {
            return Err(error.with_context(format_args!("could not wait in background: {e}")));
        }
        return Err(error);
    }
    let length = fs::metadata(&output)
        .map_err(|e| uncertain_io(e, timeout_certainty))?
        .len();
    if length > 4 * 1024 * 1024 {
        return Err(Error::new(
            ErrorKind::ResultEncoding,
            Phase::Decode,
            timeout_certainty,
            "Frida response exceeds 4 MiB",
        ));
    }
    let value: Value =
        serde_json::from_slice(&fs::read(output).map_err(|e| uncertain_io(e, timeout_certainty))?)
            .map_err(|e| {
                Error::new(
                    ErrorKind::Protocol,
                    Phase::Decode,
                    timeout_certainty,
                    format!("Invalid helper response: {e}"),
                )
            })?;
    response::decode(value)
}

fn uncertain_io(error: std::io::Error, certainty: Certainty) -> Error {
    Error::new(ErrorKind::Io, Phase::Decode, certainty, error.to_string()).caused_by(error)
}

#[cfg(test)]
mod tests;
