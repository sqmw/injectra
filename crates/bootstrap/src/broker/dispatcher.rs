use crate::{Command, Receipt};
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc;

const MAX_USED_REQUESTS: usize = 100_000;

pub(super) struct Pending {
    pub(super) session: String,
    pub(super) command: Command,
    pub(super) dispatched: bool,
    pub(super) sender: mpsc::Sender<Result<Value>>,
}

#[derive(Default)]
pub(super) struct Dispatcher {
    pending: HashMap<String, Pending>,
    used_requests: HashSet<String>,
    used_request_order: VecDeque<String>,
}

impl Dispatcher {
    pub(super) fn reserve_request(&mut self, request: &str) -> Result<()> {
        if self.used_requests.contains(request) {
            return Err(super::invalid(
                "Request identity was already used; not replayed",
            ));
        }
        if self.used_requests.len() >= MAX_USED_REQUESTS {
            self.evict_completed_used_requests();
            if self.used_requests.len() >= MAX_USED_REQUESTS {
                return Err(super::invalid("Controller request history limit reached"));
            }
        }
        self.used_requests.insert(request.to_string());
        self.used_request_order.push_back(request.to_string());
        Ok(())
    }

    pub(super) fn has_pending_for(&self, session: &str, page: &str) -> bool {
        self.pending
            .values()
            .any(|p| p.session == session && p.command.page == page)
    }

    pub(super) fn insert_pending(
        &mut self,
        request_id: String,
        session: String,
        command: Command,
        sender: mpsc::Sender<Result<Value>>,
    ) {
        self.pending.insert(
            request_id,
            Pending {
                session,
                command,
                dispatched: false,
                sender,
            },
        );
    }

    pub(super) fn mark_dispatched(&mut self, request_id: &str) {
        if let Some(p) = self.pending.get_mut(request_id) {
            p.dispatched = true;
        }
    }

    pub(super) fn take_pending(&mut self, request_id: &str) -> Option<Pending> {
        self.pending.remove(request_id)
    }

    pub(super) fn validate_and_take_receipt(
        &mut self,
        session: &str,
        r: &Receipt,
    ) -> Result<Option<Pending>> {
        let Some(p) = self.pending.get(&r.request_id) else {
            return Ok(None); // duplicate/late receipt, never replay
        };
        if p.session != session
            || p.command.page != r.page
            || p.command.generation != r.generation
            || p.command.revision != r.revision
        {
            return Err(super::invalid("Receipt identity/revision mismatch"));
        }
        if !p.dispatched {
            return Err(super::invalid("Receipt arrived before dispatch"));
        }
        if !["NotExecuted", "Executed", "Unknown"].contains(&r.certainty.as_str())
            || r.ok && r.certainty != "Executed"
        {
            return Err(super::invalid("Invalid execution certainty"));
        }
        Ok(self.pending.remove(&r.request_id))
    }

    pub(super) fn fail_session(&mut self, session: &str, why: &str) {
        let ids = self
            .pending
            .iter()
            .filter(|(_, p)| p.session == session)
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        for id in ids {
            if let Some(p) = self.pending.remove(&id) {
                let _ = p.sender.send(Err(super::lost(p.dispatched, why)));
            }
        }
    }

    pub(super) fn fail_pages(&mut self, session: &str, expired: &[String], why: &str) {
        let obsolete = self
            .pending
            .iter()
            .filter(|(_, p)| p.session == session && expired.contains(&p.command.page))
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        for id in obsolete {
            if let Some(p) = self.pending.remove(&id) {
                let _ = p.sender.send(Err(super::lost(p.dispatched, why)));
            }
        }
    }

    fn evict_completed_used_requests(&mut self) {
        let mut deferred = VecDeque::new();
        while self.used_requests.len() >= MAX_USED_REQUESTS {
            let Some(oldest) = self.used_request_order.pop_front() else {
                break;
            };
            if self.pending.contains_key(&oldest) {
                deferred.push_back(oldest);
            } else {
                self.used_requests.remove(&oldest);
            }
        }
        while let Some(id) = deferred.pop_back() {
            self.used_request_order.push_front(id);
        }
    }
}

pub(super) fn receipt_result(r: Receipt) -> Result<Value> {
    if r.ok {
        Ok(r.value)
    } else {
        Err(Error::new(
            ErrorKind::Execution,
            Phase::Execute,
            match r.certainty.as_str() {
                "NotExecuted" => Certainty::NotExecuted,
                "Unknown" => Certainty::Unknown,
                _ => Certainty::Executed,
            },
            r.error.unwrap_or_else(|| "Target execution failed".into()),
        ))
    }
}
