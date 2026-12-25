use super::*;
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_SAMPLE: AtomicU64 = AtomicU64::new(0);

// These helpers only exchange files. No Python packages or applications needed.
fn sample(script: &str, deadline: Duration) -> (PathBuf, Result<Value>) {
    let root = std::env::temp_dir().join(format!(
        "injectra-worker-test-{}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        NEXT_SAMPLE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root).unwrap();
    let entry = root.join("fixture.py");
    fs::write(&entry, script).unwrap();
    fs::write(
        root.join("request_runner.py"),
        include_str!("../../helper/request_runner.py"),
    )
    .unwrap();
    let python = if cfg!(windows) { "python" } else { "python3" };
    let mut run = Request::create(&root.join("requests")).unwrap();
    let value = execute(
        &mut run,
        Path::new(python),
        &entry,
        json!({"test":true}),
        deadline,
        Certainty::Unknown,
    );
    (root, run.finish(value))
}

#[test]
fn decoded_success_and_business_error_leave_no_request_files() {
    let (root, ok) = sample(
        r#"print('{"schema":1,"ok":true,"value":17}')"#,
        Duration::from_secs(15),
    );
    assert_eq!(ok.unwrap(), 17);
    assert_eq!(fs::read_dir(root.join("requests")).unwrap().count(), 0);
    fs::remove_dir_all(root).unwrap();

    let (root, err) = sample(
        r#"print('{"schema":1,"ok":false,"error":{"kind":"target_not_found","certainty":"NotExecuted","message":"gone"}}')"#,
        Duration::from_secs(15),
    );
    let err = err.unwrap_err();
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::TargetNotFound, Certainty::NotExecuted)
    );
    assert_eq!(fs::read_dir(root.join("requests")).unwrap().count(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn protocol_failure_keeps_diagnostics_and_certainty() {
    let (root, result) = sample(
        "import sys\nprint('trace',file=sys.stderr)\nprint('malformed')",
        Duration::from_secs(15),
    );
    let err = result.unwrap_err();
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::Protocol, Certainty::Unknown)
    );
    let dir = fs::read_dir(root.join("requests"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert!(err.to_string().contains(&dir.display().to_string()));
    assert_eq!(
        fs::read_to_string(dir.join("diagnostic.log"))
            .unwrap()
            .trim(),
        "trace"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn timeout_does_not_interrupt_a_late_write() {
    let (root, result) = sample(
        r#"
from pathlib import Path
import sys, time
directory=Path(sys.argv[1]).parent
for _ in range(500):
    if (directory/".retain-v1").is_file(): break
    time.sleep(0.01)
print("after timeout", file=sys.stderr, flush=True)
"#,
        Duration::ZERO,
    );
    let err = result.unwrap_err();
    assert_eq!(
        (err.kind, err.certainty),
        (ErrorKind::Timeout, Certainty::Unknown)
    );
    let dir = fs::read_dir(root.join("requests"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let end = Instant::now() + Duration::from_secs(15);
    while !dir.join(".worker-exited").is_file() && Instant::now() < end {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(dir.join(".worker-exited").is_file());
    assert_eq!(
        fs::read_to_string(dir.join("diagnostic.log"))
            .unwrap()
            .trim(),
        "after timeout"
    );
    fs::remove_dir_all(root).unwrap();
}
