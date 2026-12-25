use crate::{AgentLog, Command, Hello, Page, Receipt, Registered, TargetStatus, auth};
use injectra_core::Result;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Notify;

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
        self.connections.insert(
            session.clone(),
            Connection {
                public_id: uuid::Uuid::new_v4().to_string(),
                history: VecDeque::new(),
                artifact: hello.artifact,
                instance: instance.clone(),
                pid: hello.pid,
                pages: HashMap::new(),
                applied: HashMap::new(),
                queue: VecDeque::new(),
                notify: Arc::new(Notify::new()),
                last_seen: Instant::now(),
            },
        );
        (Registered { session, instance }, replaced)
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
            .ok_or_else(|| super::invalid("Unknown bridge session"))?
            .last_seen = Instant::now();
        Ok(())
    }

    pub(super) fn poll_notifier(&self, session: &str) -> Result<Arc<Notify>> {
        Ok(self
            .connections
            .get(session)
            .ok_or_else(|| super::invalid("Unknown bridge session"))?
            .notify
            .clone())
    }

    pub(super) fn pop_command(&mut self, session: &str) -> Result<Option<Command>> {
        let c = self
            .connections
            .get_mut(session)
            .ok_or_else(|| super::invalid("Unknown bridge session"))?;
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
            .ok_or_else(|| super::invalid("Unknown bridge session"))?;
        c.last_seen = Instant::now();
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
        self.connections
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
            .collect()
    }
}
