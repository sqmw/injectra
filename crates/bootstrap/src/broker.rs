mod auth_store;
mod dispatcher;
mod event_log;
mod session_store;

use crate::{
    AgentLog, Challenge, Command, Event, Hello, Page, Receipt, Register, Registered, Report,
    TargetStatus, auth,
};
use auth_store::AuthStore;
use dispatcher::{Dispatcher, receipt_result};
use event_log::EventLog;
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use serde_json::{Value, json};
use session_store::SessionStore;
use std::collections::HashMap;
use std::sync::{
    Arc, Condvar, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};
use tokio::sync::Notify;

const LEASE: Duration = Duration::from_secs(30);
pub(crate) const UNKNOWN_SESSION_MESSAGE: &str = "Unknown bridge session";

#[derive(Default)]
struct Inner {
    auth: AuthStore,
    sessions: SessionStore,
    dispatcher: Dispatcher,
    events: EventLog,
}

impl Inner {
    fn sweep(&mut self) {
        self.auth.sweep(LEASE);
        for session in self.sessions.sweep_expired(LEASE) {
            self.dispatcher
                .fail_session(&session, "Bridge heartbeat expired");
        }
    }

    fn invalidate(&mut self, session: &str, why: &str) {
        self.sessions.remove(session);
        self.dispatcher.fail_session(session, why);
    }

    fn complete(&mut self, session: &str, r: Receipt) -> Result<()> {
        let Some(p) = self.dispatcher.validate_and_take_receipt(session, &r)? else {
            return Ok(());
        };
        let (artifact, instance) = self
            .sessions
            .apply_receipt(session, &r, &p.command.operation);
        self.events.push(
            &artifact,
            &instance,
            Some(r.page.clone()),
            Some(r.generation.clone()),
            "receipt",
            json!(&r),
        );
        let _ = p.sender.send(receipt_result(r));
        Ok(())
    }

    fn record_log(&mut self, session: &str, artifact: &str, instance: &str, mut log: AgentLog) {
        if !self.sessions.has_history(session, &log) {
            return;
        }
        log.message.truncate(log.message.floor_char_boundary(8192));
        self.events.push(
            artifact,
            instance,
            Some(log.page.clone()),
            Some(log.generation.clone()),
            "console",
            json!(log),
        );
    }
}

#[derive(Default)]
pub struct Broker {
    inner: Mutex<Inner>,
    ready_cv: Condvar,
    shutting_down: AtomicBool,
}

fn invalid(message: &str) -> Error {
    Error::prepare(ErrorKind::InvalidInput, message)
}

fn unknown_session() -> Error {
    Error::prepare(ErrorKind::Connection, UNKNOWN_SESSION_MESSAGE)
}

fn lost(dispatched: bool, message: &str) -> Error {
    Error::new(
        ErrorKind::Connection,
        Phase::Submit,
        if dispatched {
            Certainty::Unknown
        } else {
            Certainty::NotExecuted
        },
        message,
    )
}

fn target_key(session: &str, page: &Page) -> String {
    format!("{session}:{}:{}", page.id, page.generation)
}

fn token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
}

impl Broker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_shutting_down(&self) -> bool {
        self.shutting_down.load(Ordering::Acquire)
    }

    /// Signal graceful broker shutdown: fail in-flight commands, wake all long-pollers
    /// immediately (so HTTP `/bridge/poll` replies `503 + Connection: close`), and wake waiters.
    pub fn begin_shutdown(&self) {
        self.shutting_down.store(true, Ordering::Release);
        let mut inner = self.inner.lock().unwrap();
        inner.sessions.notify_all_waiters();
        for session in inner.sessions.all_sessions() {
            inner
                .dispatcher
                .fail_session(&session, "Bridge shutting down");
        }
        self.ready_cv.notify_all();
    }

    /// Block until at least one authenticated session completes its initial `/bridge/report`,
    /// `stop` becomes true, the broker enters shutdown, or `timeout` elapses.
    pub fn wait_for_ready(&self, timeout: Duration, stop: &AtomicBool) -> bool {
        let deadline = Instant::now() + timeout;
        let mut inner = self.inner.lock().unwrap();
        loop {
            inner.sweep();
            if inner.sessions.has_reported_session() {
                return true;
            }
            if stop.load(Ordering::Relaxed) || self.is_shutting_down() {
                return false;
            }
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return false;
            };
            let wait = remaining.min(Duration::from_millis(100));
            let (guard, _) = self.ready_cv.wait_timeout(inner, wait).unwrap();
            inner = guard;
        }
    }

    pub fn register_artifact(&self, artifact: &str, key: &str) -> Result<()> {
        self.inner
            .lock()
            .unwrap()
            .auth
            .register_artifact(artifact, key)
    }

    pub fn unregister_artifact(&self, artifact: &str) {
        let mut inner = self.inner.lock().unwrap();
        inner.auth.unregister_artifact(artifact);
        for session in inner.sessions.remove_by_artifact(artifact) {
            inner.dispatcher.fail_session(&session, "Artifact detached");
        }
    }

    pub fn challenge(&self, hello: Hello) -> Result<Challenge> {
        let mut inner = self.inner.lock().unwrap();
        inner.sweep();
        inner.auth.challenge(hello)
    }

    pub fn authenticate(&self, register: Register) -> Result<Registered> {
        let mut inner = self.inner.lock().unwrap();
        inner.sweep();
        let hello = inner.auth.authenticate(register)?;
        let (registered, replaced) = inner.sessions.create(hello);
        for old in replaced {
            inner
                .dispatcher
                .fail_session(&old, "Bridge reconnected; previous session invalidated");
        }
        Ok(registered)
    }

    pub fn touch(&self, session: &str) -> Result<()> {
        let mut inner = self.inner.lock().unwrap();
        inner.sweep();
        inner.sessions.touch(session)
    }

    pub(crate) fn poll_notifier(&self, session: &str) -> Result<Arc<Notify>> {
        let mut inner = self.inner.lock().unwrap();
        inner.sweep();
        inner.sessions.poll_notifier(session)
    }

    pub fn poll(&self, session: &str) -> Result<Option<Command>> {
        let mut inner = self.inner.lock().unwrap();
        inner.sweep();
        let command = inner.sessions.pop_command(session)?;
        if let Some(ref cmd) = command {
            inner.dispatcher.mark_dispatched(&cmd.request_id);
        }
        Ok(command)
    }

    pub fn report(&self, session: &str, report: Report) -> Result<()> {
        if report.pages.len() > 256 || report.receipts.len() > 64 || report.logs.len() > 100 {
            return Err(invalid("Bridge report exceeds bounds"));
        }
        let mut pages = HashMap::new();
        for p in report.pages {
            if !token(&p.id)
                || !token(&p.generation)
                || p.url.len() > 16384
                || p.title.len() > 4096
                || pages.insert(p.id.clone(), p).is_some()
            {
                return Err(invalid("Invalid or duplicate page identity"));
            }
        }
        let mut inner = self.inner.lock().unwrap();
        inner.sweep();
        let (artifact, instance, expired) = inner.sessions.update_pages(session, pages)?;
        // A receipt may confirm execution that completed just before navigation. Match
        // the original command before invalidating unanswered requests for old pages.
        for receipt in report.receipts {
            inner.complete(session, receipt)?;
        }
        inner.dispatcher.fail_pages(
            session,
            &expired,
            "Page generation changed before a confirmed receipt",
        );
        inner.sessions.retain_unexpired_queue(session, &expired);
        for log in report.logs {
            inner.record_log(session, &artifact, &instance, log);
        }
        self.ready_cv.notify_all();
        Ok(())
    }

    pub fn disconnect(&self, session: &str) {
        self.inner
            .lock()
            .unwrap()
            .invalidate(session, "Bridge disconnected");
    }

    pub fn targets(&self) -> Vec<TargetStatus> {
        let mut inner = self.inner.lock().unwrap();
        inner.sweep();
        inner.sessions.targets()
    }

    pub fn events(&self, after: u64) -> Vec<Event> {
        self.inner.lock().unwrap().events.after(after)
    }

    pub fn submit(
        &self,
        target: &str,
        revision: &str,
        source: &str,
        timeout: Duration,
    ) -> Result<Value> {
        self.dispatch(target, revision, "evaluate", source, timeout, None)
    }

    pub fn submit_with_request_id(
        &self,
        target: &str,
        revision: &str,
        source: &str,
        request_id: &str,
        timeout: Duration,
    ) -> Result<Value> {
        self.dispatch(
            target,
            revision,
            "evaluate",
            source,
            timeout,
            Some(request_id),
        )
    }

    fn dispatch(
        &self,
        target: &str,
        revision: &str,
        operation: &str,
        source: &str,
        timeout: Duration,
        requested_id: Option<&str>,
    ) -> Result<Value> {
        if source.len() > 4 * 1024 * 1024 || revision.len() > 256 {
            return Err(invalid("Execution input exceeds bounds"));
        }
        let (tx, rx) = mpsc::channel();
        let request = requested_id
            .map(String::from)
            .unwrap_or_else(auth::random_token);
        if !token(&request) {
            return Err(invalid("Invalid request identity"));
        }
        {
            let mut inner = self.inner.lock().unwrap();
            inner.sweep();
            inner.dispatcher.reserve_request(&request)?;
            let (session, page) = inner.sessions.find_target(target).ok_or_else(|| {
                Error::prepare(ErrorKind::TargetNotFound, "Page is stale or disconnected")
            })?;
            if inner.dispatcher.has_pending_for(&session, &page.id) {
                return Err(invalid("An execution is already pending for this target"));
            }
            let command = Command {
                request_id: request.clone(),
                page: page.id,
                generation: page.generation,
                revision: revision.into(),
                operation: operation.into(),
                source: source.into(),
            };
            inner.sessions.enqueue_command(&session, command.clone());
            inner
                .dispatcher
                .insert_pending(request.clone(), session, command, tx);
        }
        match rx.recv_timeout(timeout) {
            Ok(result) => result,
            Err(_) => {
                let mut inner = self.inner.lock().unwrap();
                if let Some(p) = inner.dispatcher.take_pending(&request) {
                    inner
                        .sessions
                        .on_timeout(&p.session, &request, &p.command.page, p.dispatched);
                    return Err(Error::new(
                        ErrorKind::Timeout,
                        Phase::Submit,
                        if p.dispatched {
                            Certainty::Unknown
                        } else {
                            Certainty::NotExecuted
                        },
                        "Bootstrap execution deadline exceeded; not replayed",
                    ));
                }
                // Receipt removal and channel delivery race at the deadline: prefer a
                // delivered confirmation, otherwise the outcome remains unknown.
                rx.try_recv().unwrap_or_else(|_| {
                    Err(Error::new(
                        ErrorKind::Timeout,
                        Phase::Submit,
                        Certainty::Unknown,
                        "Bootstrap receipt raced deadline",
                    ))
                })
            }
        }
    }
}
