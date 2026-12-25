//! Request directories are private to their creating controller. A timed-out
//! worker can finish after that controller has exited, even in a different run.
use injectra_core::{Certainty, ErrorKind, Result};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const LIMIT: usize = 32;
const EXITED: &str = ".worker-exited";
const RETAIN: &str = ".retain-v1";
static NEXT: AtomicU64 = AtomicU64::new(0);

pub(super) struct Request {
    dir: PathBuf,
    started: bool,
    clean_exit: bool,
}

impl Request {
    pub(super) fn create(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        if let Err(e) = prune(root, LIMIT) {
            warn(root, &e);
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let dir = root.join(format!(
            "{}-{}-{}-v1",
            std::process::id(),
            stamp.as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = builder;
            builder.mode(0o700);
            builder
        };
        builder.create(&dir)?;
        Ok(Self {
            dir,
            started: false,
            clean_exit: false,
        })
    }

    pub(super) fn path(&self) -> &Path {
        &self.dir
    }
    pub(super) fn started(&mut self) {
        self.started = true;
    }

    pub(super) fn exited(&mut self, success: bool) {
        self.clean_exit = success;
    }

    pub(super) fn finish<T>(self, result: Result<T>) -> Result<T> {
        let retain = !self.clean_exit
            || result.as_ref().is_err_and(|err| {
                err.certainty == Certainty::Unknown
                    || matches!(
                        err.kind,
                        ErrorKind::Timeout
                            | ErrorKind::Io
                            | ErrorKind::Protocol
                            | ErrorKind::ResultEncoding
                    )
            });
        let cleanup = self.dispose(retain);
        if let Err(ref error) = cleanup {
            warn(&self.dir, error);
        }
        result.map_err(|err| match cleanup {
            Err(e) => err.with_context(format_args!(
                "request cleanup failed: {e}; {}",
                self.dir.display()
            )),
            Ok(()) if retain => {
                err.with_context(format_args!("diagnostics: {}", self.dir.display()))
            }
            Ok(()) => err,
        })
    }

    fn dispose(&self, retain: bool) -> io::Result<()> {
        if !self.started {
            // Preparation or spawn failed, so there is no asynchronous writer.
            fs::File::create_new(self.dir.join(EXITED))?;
        }
        if !retain {
            if marker(&self.dir, EXITED).is_none() {
                return Err(io::Error::other("worker exit unconfirmed, keeping request"));
            }
            return remove_owned(&self.dir);
        }
        // Last write by the controller. The runner owns the other marker.
        fs::File::create_new(self.dir.join(RETAIN))?;
        prune(self.dir.parent().expect("request parent"), LIMIT)
    }
}

fn warn(path: &Path, error: &io::Error) {
    let _ = writeln!(
        io::stderr().lock(),
        "Request maintenance failed for {}: {error}",
        path.display()
    );
}

fn marker(dir: &Path, name: &str) -> Option<SystemTime> {
    let meta = fs::symlink_metadata(dir.join(name)).ok()?;
    if !meta.is_file() || meta.len() != 0 {
        return None;
    }
    meta.modified().ok()
}

fn check_contents(dir: &Path) -> io::Result<()> {
    // Refuse unexpected contents, subdirectories and links. Never recursively
    // remove an old cache, and keep the markers until all data files are gone.
    if !fs::symlink_metadata(dir)?.is_dir() {
        return Err(io::Error::other("request directory changed type"));
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file()
            || !matches!(
                entry.file_name().to_str(),
                Some("request.json" | "response.json" | "diagnostic.log" | EXITED | RETAIN)
            )
        {
            return Err(io::Error::other("unexpected request contents"));
        }
    }
    Ok(())
}

fn remove_owned(dir: &Path) -> io::Result<()> {
    check_contents(dir)?;
    for name in [
        "request.json",
        "response.json",
        "diagnostic.log",
        RETAIN,
        EXITED,
    ] {
        match fs::remove_file(dir.join(name)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            other => other?,
        }
    }
    fs::remove_dir(dir)
}

fn managed(name: &str) -> bool {
    let Some(stem) = name.strip_suffix("-v1") else {
        return false;
    };
    let mut pieces = stem.split('-');
    (0..3).all(|_| {
        pieces
            .next()
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    }) && pieces.next().is_none()
}

fn prune(root: &Path, limit: usize) -> io::Result<()> {
    let mut complete = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_name().to_str().is_some_and(managed) {
            continue;
        }
        let dir = entry.path();
        if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            continue;
        }
        if let (Some(worker), Some(controller)) = (marker(&dir, EXITED), marker(&dir, RETAIN))
            && check_contents(&dir).is_ok()
        {
            complete.push((worker.max(controller), dir));
        }
    }
    if complete.len() <= limit {
        return Ok(());
    }
    complete.sort_unstable();
    let count = complete.len() - limit;
    for (_, dir) in complete.into_iter().take(count) {
        if let Err(e) = remove_owned(&dir)
            && e.kind() != io::ErrorKind::NotFound
        {
            warn(&dir, &e);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
