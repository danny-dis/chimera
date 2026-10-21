use super::*;
use ghost_core::event::{Event, EventType};
use std::time::Duration;

const ATTEMPTS: usize = 3;
const RETRY_DELAY: Duration = Duration::from_millis(25);

/// Completed effects, not an executable job: recovery only retries persistence.
#[derive(Debug)]
pub(super) struct PendingWrite {
    expected: Job,
    replacement: Job,
    event: Option<EventType>,
    cancellation_result: Option<serde_json::Value>,
}
impl PendingWrite {
    pub(super) fn new(
        expected: Job,
        replacement: Job,
        event: Option<EventType>,
        cancellation_result: Option<serde_json::Value>,
    ) -> Self {
        Self {
            expected,
            replacement,
            event,
            cancellation_result,
        }
    }

    pub(super) fn merge_shutdown_cancel(&mut self) {
        let result = self
            .replacement
            .result
            .clone()
            .or_else(|| self.cancellation_result.clone());
        self.replacement.mark_cancelled();
        self.replacement.result = result.clone();
        self.cancellation_result = result;
        self.event = Some(EventType::JobCancelled);
    }
}

impl Scheduler {
    pub(super) async fn read_with_retry(&self, id: JobId) -> Result<Job> {
        for attempt in 0..ATTEMPTS {
            match self.store.get(id).await {
                Ok(job) => return Ok(job),
                Err(error) => {
                    tracing::warn!(%id, %error, attempt, "owned job read failed; retrying without discarding ownership");
                    if attempt + 1 == ATTEMPTS {
                        return Err(error);
                    }
                    tokio::time::sleep(RETRY_DELAY).await;
                }
            }
        }
        unreachable!("nonzero retry budget")
    }

    pub(super) async fn execute_job(
        &self,
        claimed: Job,
        cancel: Arc<tokio::sync::Notify>,
        cancelled: Arc<AtomicBool>,
    ) {
        let id = claimed.id;
        match self.read_with_retry(id).await {
            Ok(current)
                if !same_request(&current, &claimed)
                    || (current.status == JobStatus::Running && !same_job(&current, &claimed)) =>
            {
                self.interrupt_owned(
                    &claimed,
                    "execution claim changed before dispatch; stale worker not executed",
                )
                .await;
                return;
            }
            Ok(current) if current.status == JobStatus::Running => {}
            Ok(current) if current.status == JobStatus::Cancelled => {
                let mut replacement = current.clone();
                replacement.result = self.retained_job_result(&claimed, "fail");
                let cancellation_result = replacement.result.clone();
                self.finish_or_defer(PendingWrite::new(
                    current,
                    replacement,
                    None,
                    cancellation_result,
                ))
                .await;
                return;
            }
            Ok(_) => {
                self.running.lock().await.remove(&id);
                return;
            }
            Err(error) => {
                self.interrupt_owned(&claimed, &format!("interrupted before execution: store reads exhausted: {error}; effects not re-executed")).await;
                return;
            }
        }
        // Run exactly once. Everything after this point is persistence-only.
        let outcome = self.run_slice(&claimed, cancel, cancelled.clone()).await;
        let cancellation_result = self.retained_job_result(&claimed, "fail");
        let mut replacement = claimed.clone();
        let event = if cancelled.load(Ordering::SeqCst) || matches!(&outcome, Err(Cancelled)) {
            replacement.mark_cancelled();
            replacement.result = cancellation_result.clone();
            Some(EventType::JobCancelled)
        } else {
            match outcome {
                Ok(Completed::Passed { result }) => {
                    replacement.mark_succeeded(result);
                    Some(EventType::JobCompleted)
                }
                Ok(Completed::Failed { error, result }) => {
                    replacement.mark_failed(error);
                    replacement.result = result;
                    Some(EventType::JobFailed)
                }
                Err(Cancelled) => unreachable!("cancellation handled above"),
            }
        };
        self.finish_or_defer(PendingWrite::new(
            claimed,
            replacement,
            event,
            cancellation_result,
        ))
        .await;
    }

    pub(super) async fn finish_or_defer(&self, mut write: PendingWrite) {
        let id = write.expected.id;
        if self.persist_write(&mut write).await {
            self.running.lock().await.remove(&id);
        } else {
            tracing::warn!(%id, "completed outcome retained for dispatcher persistence recovery; worker will not be re-executed");
            self.pending_writes.lock().await.insert(id, write);
        }
    }

    pub(super) async fn recover_pending(&self) {
        // Keep queued snapshots owned even if the dispatcher is dropped mid-retry.
        let mut pending = self.pending_writes.lock().await;
        let mut resolved = Vec::new();
        for (id, write) in pending.iter_mut() {
            if self.persist_write(write).await {
                resolved.push(*id);
            }
        }
        for id in resolved {
            pending.remove(&id);
            self.running.lock().await.remove(&id);
        }
    }

    async fn committed_event(&self, write: &PendingWrite) {
        if let Some(event) = write.event {
            if let Err(error) = self
                .event_bus
                .publish(Event::for_job(event, write.expected.id))
                .await
            {
                tracing::warn!(id = %write.expected.id, %error, "terminal state persisted but event publication failed");
            }
        }
    }

    async fn persist_write(&self, write: &mut PendingWrite) -> bool {
        for attempt in 0..ATTEMPTS {
            match cas::compare_and_set(&self.store, &write.expected, &write.replacement).await {
                Ok(true) => {
                    self.committed_event(write).await;
                    return true;
                }
                Ok(false) => {} // Read and classify the winner; never blindly overwrite.
                Err(error) => {
                    tracing::warn!(id = %write.expected.id, %error, attempt, "terminal persistence failed; retaining completed snapshots");
                }
            }
            match self.store.get(write.expected.id).await {
                // A store may commit and then fail acknowledgement. Exact readback
                // proves persistence, without repeating execution or changing timestamps.
                Ok(current) if same_job(&current, &write.replacement) => {
                    self.committed_event(write).await;
                    return true;
                }
                Ok(current) if current.status == JobStatus::Cancelled => {
                    if !same_request(&current, &write.expected) {
                        tracing::error!(id = %current.id, "cancelled request changed; stale evidence retained without attachment");
                        return false;
                    }
                    let Some(result) = write.cancellation_result.clone() else {
                        return true;
                    };
                    if current.result.as_ref() == Some(&result) {
                        return true;
                    }
                    write.expected = current.clone();
                    write.replacement = current;
                    write.replacement.result = Some(result);
                    write.event = None; // Evidence attachment is not a new terminal transition.
                }
                Ok(current) if current.status.is_terminal() => return true,
                Ok(current) if current.status == JobStatus::Running => {
                    if !same_job(&current, &write.expected) {
                        tracing::error!(id = %current.id, "running claim changed; completed outcome retained without overwriting current authority");
                        return false;
                    }
                }
                Ok(current) => {
                    tracing::warn!(id = %current.id, status = %current.status, "unexpected active state; completed outcome retained, not replayed");
                }
                Err(error) => {
                    tracing::warn!(id = %write.expected.id, %error, attempt, "terminal winner read unavailable; ownership retained");
                }
            }
            if attempt + 1 < ATTEMPTS {
                tokio::time::sleep(RETRY_DELAY).await;
            }
        }
        false
    }
}

pub(super) fn same_job(left: &Job, right: &Job) -> bool {
    // Job's whole-snapshot CAS uses this same serialized comparison contract.
    match (serde_json::to_value(left), serde_json::to_value(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

pub(super) fn same_request(left: &Job, right: &Job) -> bool {
    left.id == right.id
        && left.job_type == right.job_type
        && left.created_at == right.created_at
        && left.input == right.input
        && left.description == right.description
}
