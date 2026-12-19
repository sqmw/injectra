use super::*;
use injectra_core::{Error, Phase};
use std::time::Duration;

struct Root(PathBuf);
impl Root {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "injectra-request-test-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn active(&self) -> Request {
        let mut req = Request::create(&self.0).unwrap();
        req.started();
        fs::write(req.dir.join("request.json"), b"{}").unwrap();
        fs::write(req.dir.join("diagnostic.log"), b"original").unwrap();
        req
    }
}
impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn exit(req: &mut Request) {
    req.exited(true);
    fs::File::create_new(req.dir.join(EXITED)).unwrap();
}
fn failure() -> Result<()> {
    Err(Error::new(
        ErrorKind::Protocol,
        Phase::Decode,
        Certainty::Unknown,
        "bad response",
    ))
}

#[test]
fn keeps_only_latest_32_confirmed_failures_without_touching_live_or_legacy_runs() {
    let root = Root::new();
    let mut active = root.active();
    let mut decoding = root.active();
    exit(&mut decoding);
    let late = root.active();
    let dir = late.dir.clone();
    late.finish(failure()).unwrap_err();
    let legacy = root.0.join("123-456");
    fs::create_dir(&legacy).unwrap();
    let mut paths = Vec::new();
    for i in 0..LIMIT + 3 {
        let mut req = root.active();
        exit(&mut req);
        let path = req.dir.clone();
        let error = req.finish(failure()).unwrap_err();
        assert!(error.to_string().contains("diagnostics:"));
        for marker in [EXITED, RETAIN] {
            fs::OpenOptions::new()
                .write(true)
                .open(path.join(marker))
                .unwrap()
                .set_modified(UNIX_EPOCH + Duration::from_secs(1_700_000_000 + i as u64))
                .unwrap();
        }
        paths.push(path);
    }
    for (i, path) in paths.iter().enumerate() {
        assert_eq!(path.exists(), i >= 3);
    }
    assert_eq!(
        fs::read(paths.last().unwrap().join("diagnostic.log")).unwrap(),
        b"original"
    );
    assert!(active.dir.is_dir() && decoding.dir.is_dir() && legacy.is_dir());
    fs::write(dir.join("diagnostic.log"), b"still writing").unwrap();
    prune(&root.0, 0).unwrap();
    assert_eq!(
        fs::read(dir.join("diagnostic.log")).unwrap(),
        b"still writing"
    );
    fs::File::create_new(dir.join(EXITED)).unwrap();
    prune(&root.0, 0).unwrap();
    assert!(!dir.exists());
    assert!(active.dir.is_dir() && decoding.dir.is_dir() && legacy.is_dir());
    decoding.finish(Ok(())).unwrap();
    exit(&mut active);
    active.finish(Ok(())).unwrap();
}

#[test]
fn unconfirmed_abnormal_and_foreign_directories_are_never_assumed_successful() {
    let root = Root::new();
    let mut crashed = root.active();
    let path = crashed.dir.clone();
    exit(&mut crashed);
    crashed.exited(false);
    assert_eq!(crashed.finish(Ok(17)).unwrap(), 17);
    assert!(path.join("diagnostic.log").exists());
    let extra = path.join("foreign");
    fs::write(&extra, b"keep").unwrap();
    let missing = root.active();
    let unknown = missing.dir.clone();
    missing.finish(failure()).unwrap_err();
    prune(&root.0, 0).unwrap();
    assert_eq!(fs::read(extra).unwrap(), b"keep");
    assert!(unknown.join("diagnostic.log").is_file());
}

#[test]
fn cleanup_failure_is_separate_from_the_original_result() {
    let root = Root::new();
    let unexpected = || {
        let mut req = root.active();
        exit(&mut req);
        fs::write(req.dir.join("foreign"), b"unowned").unwrap();
        req
    };
    let req = unexpected();
    let dir = req.dir.clone();
    let original = Error::new(
        ErrorKind::TargetNotFound,
        Phase::Connect,
        Certainty::NotExecuted,
        "missing",
    )
    .caused_by(io::Error::other("original cause"));
    let err = req.finish::<()>(Err(original)).unwrap_err();
    assert_eq!(
        (err.kind, err.phase, err.certainty),
        (
            ErrorKind::TargetNotFound,
            Phase::Connect,
            Certainty::NotExecuted
        )
    );
    assert_eq!(err.causes(), ["original cause"]);
    assert!(err.to_string().contains("request cleanup failed"));
    assert_eq!(fs::read(dir.join("foreign")).unwrap(), b"unowned");
    assert_eq!(unexpected().finish(Ok(42)).unwrap(), 42);
}

#[test]
fn independently_owned_concurrent_requests_do_not_consume_each_other() {
    let root = Root::new();
    let mut current = root.active();
    exit(&mut current);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let mut req = root.active();
                exit(&mut req);
                req.finish(Ok(())).unwrap();
            });
        }
    });
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
    assert!(current.path().is_dir());
    current.finish(Ok(())).unwrap();
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 0);
}
