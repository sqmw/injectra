use crate::{AgentLog, Command, Hello, Page, Receipt, Registered, TargetStatus, auth};
use injectra_core::Result;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Notify;

pub(crate) fn deterministic_public_id(artifact: &str, instance: &str, pid: u32) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"injectra-target-scope-v1\0");
    hasher.update(artifact.as_bytes());
    hasher.update(b"\0");
    hasher.update(instance.as_bytes());
    hasher.update(b"\0");
    hasher.update(pid.to_le_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(24);
    for b in &digest[..12] {
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

struct Connection {
    public_id: String,
    history: VecDeque<(String, String, String, String)>,
    artifact: String,
    instance: String,
    pid: u32,
    pages: HashMap<String, Page>,
    applied: HashMap<String, String>,
    queue: VecDeque<Command>,
    notify: Arc<Notify>,
    last_seen: Instant,
    reported_once: bool,
}

#[derive(Default)]
pub(super) struct SessionStore {
    connections: HashMap<String, Connection>,
}

impl SessionStore {
    pub(super) fn create(&mut self, hello: Hello) -> (Registered, Vec<String>) {
        let replaced = self
            .connections
            .iter()
            .filter(|(_, v)| {
                v.artifact == hello.artifact && (v.instance == hello.instance || v.pid == hello.pid)
            })
            .map(|(s, _)| s.clone())
            .collect::<Vec<_>>();
        for s in &replaced {
            self.remove(s);
        }
        let session = auth::random_token();
        let instance = hello.instance.clone();
        let public_id = deterministic_public_id(&hello.artifact, &instance, hello.pid);
        self.connections.insert(
            session.clone(),
            Connection {
                public_id,
                history: VecDeque::new(),
                artifact: hello.artifact,
                instance: instance.clone(),
                pid: hello.pid,
                pages: HashMap::new(),
                applied: HashMap::new(),
                queue: VecDeque::new(),
                notify: Arc::new(Notify::new()),
                last_seen: Instant::now(),
                reported_once: false,
            },
        );
        (Registered { session, instance }, replaced)
    }

    pub(super) fn notify_all_waiters(&self) {
        for conn in self.connections.values() {
            conn.notify.notify_waiters();
        }
    }

    pub(super) fn all_sessions(&self) -> Vec<String> {
        self.connections.keys().cloned().collect()
    }

    pub(super) fn has_reported_session(&self) -> bool {
        self.connections.values().any(|c| c.reported_once)
    }

    pub(super) fn remove(&mut self, session: &str) {
        if let Some(conn) = self.connections.remove(session) {
            conn.notify.notify_waiters();
        }
    }

    pub(super) fn remove_by_artifact(&mut self, artifact: &str) -> Vec<String> {
        let sessions = self
            .connections
            .iter()
            .filter(|(_, c)| c.artifact == artifact)
            .map(|(s, _)| s.clone())
            .collect::<Vec<_>>();
        for s in &sessions {
            self.remove(s);
        }
        sessions
    }

    pub(super) fn sweep_expired(&mut self, lease: Duration) -> Vec<String> {
        let expired = self
            .connections
            .iter()
            .filter(|(_, c)| c.last_seen.elapsed() > lease)
            .map(|(s, _)| s.clone())
            .collect::<Vec<_>>();
        for s in &expired {
            self.remove(s);
        }
        expired
    }

    pub(super) fn touch(&mut self, session: &str) -> Result<()> {
        self.connections
            .get_mut(session)
            .ok_or_else(super::unknown_session)?
            .last_seen = Instant::now();
        Ok(())
    }

    pub(super) fn poll_notifier(&self, session: &str) -> Result<Arc<Notify>> {
        Ok(self
            .connections
            .get(session)
            .ok_or_else(super::unknown_session)?
            .notify
            .clone())
    }

    pub(super) fn pop_command(&mut self, session: &str) -> Result<Option<Command>> {
        let c = self
            .connections
            .get_mut(session)
            .ok_or_else(super::unknown_session)?;
        let command = c.queue.pop_front();
        if let Some(ref command) = command {
            c.history.push_back((
                command.request_id.clone(),
                command.page.clone(),
                command.generation.clone(),
                command.revision.clone(),
            ));
            while c.history.len() > 256 {
                c.history.pop_front();
            }
        }
        Ok(command)
    }

    pub(super) fn update_pages(
        &mut self,
        session: &str,
        pages: HashMap<String, Page>,
    ) -> Result<(String, String, Vec<String>)> {
        let c = self
            .connections
            .get_mut(session)
            .ok_or_else(super::unknown_session)?;
        c.last_seen = Instant::now();
        c.reported_once = true;
        let expired = c
            .pages
            .iter()
            .filter(|(id, p)| {
                pages.get(*id).map(|n| n.generation.as_str()) != Some(p.generation.as_str())
            })
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        for id in &expired {
            c.applied.remove(id);
        }
        c.pages = pages;
        Ok((c.artifact.clone(), c.instance.clone(), expired))
    }

    pub(super) fn retain_unexpired_queue(&mut self, session: &str, expired: &[String]) {
        if let Some(c) = self.connections.get_mut(session) {
            c.queue.retain(|q| !expired.contains(&q.page));
        }
    }

    pub(super) fn find_target(&self, target: &str) -> Option<(String, Page)> {
        self.connections.iter().find_map(|(s, c)| {
            c.pages
                .values()
                .find(|p| super::target_key(&c.public_id, p) == target)
                .map(|p| (s.clone(), p.clone()))
        })
    }

    pub(super) fn enqueue_command(&mut self, session: &str, command: Command) {
        let conn = self.connections.get_mut(session).unwrap();
        conn.queue.push_back(command);
        conn.notify.notify_waiters();
    }

    pub(super) fn on_timeout(
        &mut self,
        session: &str,
        request_id: &str,
        page: &str,
        dispatched: bool,
    ) {
        if let Some(c) = self.connections.get_mut(session) {
            c.queue.retain(|q| q.request_id != request_id);
            if dispatched {
                c.applied.remove(page);
            }
        }
    }

    pub(super) fn apply_receipt(
        &mut self,
        session: &str,
        r: &Receipt,
        operation: &str,
    ) -> (String, String) {
        let c = self.connections.get_mut(session).unwrap();
        if !r.ok && r.certainty != "NotExecuted" {
            c.applied.remove(&r.page);
        }
        if r.ok
            && operation == "evaluate"
            && c.pages
                .get(&r.page)
                .is_some_and(|page| page.generation == r.generation)
        {
            c.applied.insert(r.page.clone(), r.revision.clone());
        }
        (c.artifact.clone(), c.instance.clone())
    }

    pub(super) fn has_history(&self, session: &str, log: &AgentLog) -> bool {
        self.connections.get(session).is_some_and(|c| {
            c.history
                .iter()
                .any(|(request, page, generation, revision)| {
                    request == &log.request_id
                        && page == &log.page
                        && generation == &log.generation
                        && revision == &log.revision
                })
        })
    }

    pub(super) fn targets(&self) -> Vec<TargetStatus> {
        let mut out: Vec<TargetStatus> = self
            .connections
            .values()
            .flat_map(|c| {
                c.pages.values().map(|p| TargetStatus {
                    id: super::target_key(&c.public_id, p),
                    artifact: c.artifact.clone(),
                    instance: c.instance.clone(),
                    pid: c.pid,
                    page: p.id.clone(),
                    generation: p.generation.clone(),
                    title: p.title.clone(),
                    url: p.url.clone(),
                    context_kind: p.context_kind,
                    parent_page: p.parent_page.clone(),
                    frame_id: p.frame_id.clone(),
                    depth: p.depth,
                    name: p.name.clone(),
                    guest_type: p.guest_type.clone(),
                    applied_revision: c.applied.get(&p.id).cloned(),
                    capabilities: vec!["web.page.evaluate".into()],
                })
            })
            .collect();
        out.sort_by(|a, b| {
            a.artifact
                .cmp(&b.artifact)
                .then_with(|| a.pid.cmp(&b.pid))
                .then_with(|| a.instance.cmp(&b.instance))
                .then_with(|| page_sort_key(&a.page).cmp(&page_sort_key(&b.page)))
                .then_with(|| a.generation.cmp(&b.generation))
                .then_with(|| a.id.cmp(&b.id))
        });
        out
    }
}

fn page_sort_key(page: &str) -> (u8, u64, &str) {
    let digits = page.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0
        && let Ok(num) = page[..digits].parse::<u64>()
    {
        return (0, num, &page[digits..]);
    }
    (1, 0, page)
}
