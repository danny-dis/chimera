use super::persistence::{same_job, same_request};
use super::*;
use ghost_core::event::{Event, EventType};
use std::time::Duration;

impl Scheduler {
    pub async fn shutdown(&self) {
        let _serial = self.shutdown_serial.lock().await;
        {
            let _lifecycle = self.lifecycle.lock().await;
            self.shutdown.store(true, Ordering::SeqCst);
        }
        if let Some(handle) = self.bg_handle.lock().await.take() {
            handle.abort();
            let _ = handle.await;
        }
        let owned: Vec<Job> = self
            .running
            .lock()
            .await
            .values()
            .map(|entry| entry.claimed.clone())
            .collect();
        for job in &owned {
            self.signal_cancel(&job.id).await;
            self.cancel_owned(job).await;
        }
        let tasks = std::mem::take(&mut *self.tasks.lock().await);
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        for (id, mut handle) in tasks {
            let outcome = tokio::time::timeout_at(deadline, &mut handle).await;
            let reason = match outcome {
                Ok(Ok(())) => continue,
                Ok(Err(error)) => {
                    format!("interrupted cleanup task: {error}; effects not re-executed")
                }
                Err(_) => {
                    handle.abort();
                    let _ = handle.await;
                    "shutdown cleanup deadline exceeded; evidence may be incomplete; effects not re-executed".into()
                }
            };
            if let Some(job) = owned.iter().find(|job| job.id == id) {
                self.interrupt_owned(job, &reason).await;
            }
        }
        self.recover_pending().await;
        if !self.running.lock().await.is_empty() {
            tracing::error!("scheduler stopped with persistence recovery pending; repair storage and restart; effects must not be replayed");
        }
    }

    async fn cancel_owned(&self, claimed: &Job) {
        let expected = claimed.clone();
        for attempt in 0..3 {
            let mut replacement = expected.clone();
            replacement.mark_cancelled();
            match cas::compare_and_set(&self.store, &expected, &replacement).await {
                Ok(true) => {
                    if let Err(error) = self
                        .event_bus
                        .publish(Event::for_job(EventType::JobCancelled, claimed.id))
                        .await
                    {
                        tracing::warn!(%error, "shutdown cancellation persisted but event publication failed");
                    }
                    return;
                }
                Ok(false) => {}
                Err(error) => {
                    tracing::warn!(id = %claimed.id, %error, "shutdown cancellation persistence unavailable")
                }
            }
            match self.store.get(claimed.id).await {
                Ok(current) if current.status.is_terminal() => return,
                Ok(current) if same_job(&current, &expected) => {}
                Ok(current) => {
                    tracing::warn!(id = %current.id, status = %current.status, "shutdown preserves unexpected committed state");
                    return;
                }
                Err(error) => {
                    tracing::warn!(id = %claimed.id, %error, "shutdown cannot read cancellation winner")
                }
            }
            if attempt < 2 {
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        }
        let mut replacement = expected.clone();
        replacement.mark_cancelled();
        self.pending_writes
            .lock()
            .await
            .entry(claimed.id)
            .and_modify(PendingWrite::merge_shutdown_cancel)
            .or_insert_with(|| {
                PendingWrite::new(expected, replacement, Some(EventType::JobCancelled), None)
            });
    }

    pub(super) async fn reap_finished(&self) {
        let finished = {
            let mut tasks = self.tasks.lock().await;
            let ids: Vec<_> = tasks
                .iter()
                .filter(|(_, handle)| handle.is_finished())
                .map(|(id, _)| *id)
                .collect();
            ids.into_iter()
                .filter_map(|id| tasks.remove(&id).map(|handle| (id, handle)))
                .collect::<Vec<_>>()
        };
        for (id, handle) in finished {
            if let Err(error) = handle.await {
                let claimed = self
                    .running
                    .lock()
                    .await
                    .get(&id)
                    .map(|entry| entry.claimed.clone());
                if let Some(claimed) = claimed {
                    self.interrupt_owned(
                        &claimed,
                        &format!("execution task failed: {error}; effects not re-executed"),
                    )
                    .await;
                }
            }
        }
    }

    pub(super) async fn interrupt_owned(&self, claimed: &Job, reason: &str) {
        let expected = match self.read_with_retry(claimed.id).await {
            Ok(current)
                if current.status.is_terminal() && current.status != JobStatus::Cancelled =>
            {
                self.running.lock().await.remove(&claimed.id);
                return;
            }
            Ok(current)
                if same_job(&current, claimed)
                    || (current.status == JobStatus::Cancelled
                        && same_request(&current, claimed)) =>
            {
                current
            }
            Ok(current) => {
                tracing::error!(id = %current.id, "interrupted claim changed; preserving current authority and retaining old outcome");
                claimed.clone()
            }
            Err(error) => {
                tracing::warn!(id = %claimed.id, %error, "interrupted owned job retained against its last known snapshot");
                claimed.clone()
            }
        };
        let mut result = self
            .retained_job_result(claimed, "fail")
            .unwrap_or_else(|| {
                if claimed.job_type == ghost_core::job::JobType::InspectStatic {
                    serde_json::json!({"kind":"static_inspection", "investigation_state":"unresolved",
                        "investigation_id":claimed.id, "runtime_verified":false})
                } else {
                    serde_json::json!({"verdict":"fail"})
                }
            });
        result
            .as_object_mut()
            .expect("retained result is an object")
            .remove("patch");
        result["capture_status"] = serde_json::json!("incomplete");
        result["interrupted"] = serde_json::json!(true);
        result["interruption_reason"] = serde_json::json!(reason);
        let mut replacement = expected.clone();
        let event = if expected.status == JobStatus::Cancelled {
            replacement.error = Some(reason.into());
            None
        } else {
            replacement.mark_failed(reason);
            Some(EventType::JobFailed)
        };
        replacement.result = Some(result.clone());
        self.finish_or_defer(PendingWrite::new(
            expected,
            replacement,
            event,
            Some(result),
        ))
        .await;
    }
}
