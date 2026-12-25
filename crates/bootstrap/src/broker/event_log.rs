use crate::Event;
use serde_json::Value;
use std::collections::VecDeque;

const MAX_EVENTS: usize = 1000;

#[derive(Default)]
pub(super) struct EventLog {
    events: VecDeque<Event>,
    sequence: u64,
}

impl EventLog {
    pub(super) fn push(
        &mut self,
        artifact: &str,
        instance: &str,
        page: Option<String>,
        generation: Option<String>,
        kind: &str,
        data: Value,
    ) {
        self.sequence += 1;
        self.events.push_back(Event {
            sequence: self.sequence,
            artifact: artifact.into(),
            instance: instance.into(),
            page,
            generation,
            kind: kind.into(),
            data,
        });
        while self.events.len() > MAX_EVENTS {
            self.events.pop_front();
        }
    }

    pub(super) fn after(&self, after: u64) -> Vec<Event> {
        self.events
            .iter()
            .filter(|e| e.sequence > after)
            .cloned()
            .collect()
    }
}
