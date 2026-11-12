//! Revision-bound dispatch and durable execution receipts.
use super::*;

impl StudioState {
    pub(super) fn sync_runs(model: &mut Model, history: &History) -> Result<()> {
        for record in model.ledger.records() {
            if let Some(run) = model.runs.get_mut(&record.request_id)
                && run.update(record)
            {
                history.save(run)?;
            }
        }
        Ok(())
    }
    pub fn start_run(
        self: &Arc<Self>,
        target: &str,
        generation: Option<String>,
        revision: &str,
        acknowledge: Option<&str>,
    ) -> Result<Value> {
        let snapshot = self.snapshot()?;
        if snapshot.revision != revision {
            return Err(ApiError::conflict(
                "Workspace revision changed; refresh before running",
            ));
        }
        snapshot.verify()?;
        let program = snapshot.mapped_program()?;
        let (actor, identity, record) = {
            let mut m = lock(&self.model)?;
            if m.runs.len() >= crate::history::MAX_RUNS {
                return Err(ApiError::conflict(
                    "Execution history capacity reached; no records were deleted",
                ));
            }
            let view = m
                .targets
                .iter()
                .find(|t| t.id == target)
                .cloned()
                .ok_or_else(ApiError::stale)?;
            if generation.as_ref().is_some_and(|g| g != &view.generation) {
                return Err(ApiError::stale());
            }
            if !view.capabilities.iter().any(|c| c == "web.page.evaluate") {
                return Err(ApiError::unsupported("Page execution is unavailable"));
            }
            let identity = target_identity(&view);
            if let Some(request) = acknowledge {
                m.ledger
                    .acknowledge_unknown(&identity, request)
                    .map_err(|e| ApiError::conflict(e.to_string()))?;
            }
            let actor = m.actor.clone().ok_or_else(ApiError::stale)?;
            let record = m
                .ledger
                .begin(identity.clone(), revision)
                .map_err(|e| ApiError::conflict(e.to_string()))?;
            let run = Run::new(&record, program.mappings.clone(), snapshot.root.clone());
            if let Err(error) = self.history.save(&run) {
                let _ = m.ledger.complete(&record.request_id, &identity, revision, ExecutionOutcome {
                    certainty: ExecutionCertainty::NotExecuted, result: None, error: Some(format!("Execution was not dispatched because provenance could not be saved: {error}")),
                });
                return Err(error);
            }
            m.runs.insert(run.request_id.clone(), run);
            (actor, identity, record)
        };
        let id = record.request_id.clone();
        let state = self.clone();
        let revision = revision.to_owned();
        let target = target.to_owned();
        tokio::spawn(async move {
            let pending = (|| {
                let mut m = lock(&state.model)?;
                m.ledger
                    .mark_submitted(&id, &identity)
                    .map_err(|_| ApiError::stale())?;
                Self::sync_runs(&mut m, &state.history)?;
                actor.submit(target, generation, revision.clone(), program.source)
            })();
            let result = match pending {
                Ok(pending) => {
                    let _ = pending.started.await;
                    if let Ok(mut m) = lock(&state.model)
                        && let Some(run) = m.runs.get_mut(&id)
                        && run.status == "queued"
                    {
                        run.status = "running".into();
                        let _ = state.history.save(run);
                        let _ = state.events.send(json!({"type":"run","run":run}));
                    }
                    pending.finished.await.unwrap_or_else(|_| {
                        Err(ApiError::unknown(
                            "Backend worker ended without execution receipt",
                        ))
                    })
                }
                Err(error) => Err(error),
            };
            state.finish_run(&id, &identity, &revision, result);
        });
        let response = json!({"request_id":record.request_id});
        self.publish();
        Ok(response)
    }
    fn finish_run(
        &self,
        id: &str,
        target: &injectra_workspace::ExecutionTarget,
        revision: &str,
        result: Result<Value>,
    ) {
        let error = result.as_ref().err().cloned();
        let outcome = match result {
            Ok(value) => ExecutionOutcome {
                certainty: ExecutionCertainty::Executed,
                result: Some(value),
                error: None,
            },
            Err(ref e) => ExecutionOutcome {
                certainty: match e.certainty.as_str() {
                    "NotExecuted" => ExecutionCertainty::NotExecuted,
                    "Executed" => ExecutionCertainty::Executed,
                    _ => ExecutionCertainty::Unknown,
                },
                result: None,
                error: Some(e.message.clone()),
            },
        };
        if let Ok(mut m) = lock(&self.model) {
            match m.ledger.complete(id, target, revision, outcome) {
                Ok(record) => {
                    if let Some(run) = m.runs.get_mut(id) {
                        run.error = error.clone();
                        run.update(&record);
                        let _ = self.history.save(run);
                        let _ = self.events.send(json!({"type":"run","run":run}));
                        if let Some(error) = error {
                            let origin = attribution(&error.message, &run.source_mappings)
                                .unwrap_or(json!({"origin":"unknown"}));
                            let _=self.events.send(json!({"type":"log","level":"error","message":error.message,"request_id":id,"target":run.target,"revision":revision,"source":origin}));
                        }
                    }
                }
                Err(_) => {
                    let _ = Self::sync_runs(&mut m, &self.history);
                }
            }
        }
        self.publish();
    }
}
