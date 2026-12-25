//! Process ownership never crosses serialization. Only the handle returned
//! by our own launch of a fresh temporary profile can authorize cleanup.
use crate::{AcquiredSessionDescriptor, DataDirPolicy};
use injectra_core::{Certainty, Error};
use std::{io, process::Child};

enum Cleanup {
    Child(Child),
    Custom(Box<dyn FnOnce() -> io::Result<()> + Send>),
}

pub struct AcquiredSession {
    pub descriptor: AcquiredSessionDescriptor,
    temporary: Option<Cleanup>,
}

impl AcquiredSession {
    pub fn retained(descriptor: AcquiredSessionDescriptor) -> Self {
        Self {
            descriptor,
            temporary: None,
        }
    }

    pub fn owned_cleanup(
        descriptor: AcquiredSessionDescriptor,
        cleanup: Box<dyn FnOnce() -> io::Result<()> + Send>,
    ) -> Self {
        Self {
            descriptor,
            temporary: Some(Cleanup::Custom(cleanup)),
        }
    }

    pub(crate) fn launched(
        descriptor: AcquiredSessionDescriptor,
        temporary: Option<Child>,
    ) -> Self {
        Self {
            descriptor,
            temporary: temporary.map(Cleanup::Child),
        }
    }

    /// On success, dropping the handle leaves the host running. On error,
    /// cleanup depends on both the original handle and target progress.
    pub fn on_failure(&mut self, error: Error) -> Error {
        let handle = self.temporary.take();
        failure(
            error,
            self.descriptor.pid,
            self.descriptor.port,
            handle.map(|cleanup| {
                move || match cleanup {
                    Cleanup::Child(mut child) => reap(&mut child),
                    Cleanup::Custom(f) => f(),
                }
            }),
        )
    }
}

pub(crate) fn owns_temporary(policy: &DataDirPolicy, extra_args: &[String]) -> bool {
    matches!(policy, DataDirPolicy::IsolatedSandbox { dir: None })
        && !extra_args.iter().any(|arg| {
            let key = arg
                .split(['=', ':'])
                .next()
                .unwrap_or("")
                .trim_start_matches(['-', '/']);
            ["user-data-dir", "profile", "profile-directory", "p"]
                .iter()
                .any(|flag| key.eq_ignore_ascii_case(flag))
        })
}

pub(crate) fn launch_failure(error: Error, child: &mut Child, port: u16, temporary: bool) -> Error {
    failure(
        error,
        Some(child.id()),
        Some(port),
        temporary.then_some(|| reap(child)),
    )
}

fn reap(child: &mut Child) -> io::Result<()> {
    if child.try_wait()?.is_none() {
        if let Err(err) = child.kill()
            && child.try_wait()?.is_none()
        {
            return Err(err);
        }
        child.wait()?;
    }
    Ok(())
}

fn failure(
    error: Error,
    pid: Option<u32>,
    port: Option<u16>,
    reap: Option<impl FnOnce() -> io::Result<()>>,
) -> Error {
    let action = match (error.certainty, reap) {
        (Certainty::NotExecuted, Some(cleanup)) => match cleanup() {
            Ok(()) => "exited".to_owned(),
            Err(err) => format!("cleanup_failed: {err}"),
        },
        _ => "retained".to_owned(),
    };
    let mut detail = format!("process={action}");
    if let Some(pid) = pid {
        detail.push_str(&format!(" pid={pid}"));
    }
    if let Some(port) = port {
        detail.push_str(&format!(" port={port}"));
    }
    error.with_context(detail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use injectra_core::{ErrorKind, Phase};

    #[test]
    fn only_implicit_isolated_profiles_are_owned() {
        let automatic = DataDirPolicy::IsolatedSandbox { dir: None };
        assert!(owns_temporary(&automatic, &["fixture.cjs".into()]));
        assert!(!owns_temporary(
            &automatic,
            &["--user-data-dir=other".into()]
        ));
        assert!(!owns_temporary(
            &automatic,
            &["-profile".into(), "other".into()]
        ));
        assert!(!owns_temporary(
            &DataDirPolicy::IsolatedSandbox {
                dir: Some("existing".into())
            },
            &[]
        ));
        for allow_attach_running in [true, false] {
            assert!(!owns_temporary(
                &DataDirPolicy::UserProfile {
                    allow_attach_running
                },
                &[]
            ));
        }
    }

    #[test]
    fn cleanup_is_explicit_and_cannot_overwrite_execution_evidence() {
        for state in [Certainty::Executed, Certainty::Unknown] {
            let error = Error::new(ErrorKind::Connection, Phase::Execute, state, "lost");
            let e = failure(error, Some(123), None, Some(|| panic!("must retain")));
            assert_eq!(e.certainty, state);
            assert!(e.to_string().contains("process=retained"));
        }
        let original = || {
            Error::new(
                ErrorKind::TargetNotFound,
                Phase::Discover,
                Certainty::NotExecuted,
                "absent",
            )
        };
        let kept = failure(original(), Some(123), None, None::<fn() -> io::Result<()>>);
        assert!(kept.to_string().contains("process=retained"));
        let e = failure(
            original(),
            Some(123),
            Some(456),
            Some(|| Err(io::Error::other("denied"))),
        );
        assert_eq!(
            (e.kind, e.phase, e.certainty),
            (
                ErrorKind::TargetNotFound,
                Phase::Discover,
                Certainty::NotExecuted
            )
        );
        assert!(
            e.to_string()
                .contains("cleanup_failed: denied pid=123 port=456")
        );
        assert!(!e.to_string().contains("process=exited"));
    }
}
