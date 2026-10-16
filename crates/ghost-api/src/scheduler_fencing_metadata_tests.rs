use super::persistence::same_request;
use super::regression_support::{configured, within, FaultStore, Fixture};
use super::*;
use ghost_core::job::JobType;

#[tokio::test]
async fn metadata_only_changes_fence_every_owned_execution_path() {
    for action in ["execute", "complete", "interrupt", "shutdown"] {
        let fixture = Fixture::new(false);
        let store = Arc::new(FaultStore::new(fixture.root.path()));
        let scheduler = configured(fixture.root.path(), store.clone());
        let mut claimed = fixture.job.clone();
        claimed.mark_running();
        store.create(&claimed).await.unwrap();
        let mut current = claimed.clone();
        current.updated_at += std::time::Duration::from_secs(1);
        assert!(same_request(&current, &claimed));
        store.update(&current).await.unwrap();
        scheduler.running.lock().await.insert(
            claimed.id,
            RunningEntry {
                claimed: claimed.clone(),
                cancel: Arc::new(tokio::sync::Notify::new()),
                cancelled: Arc::new(AtomicBool::new(false)),
            },
        );
        let mut events = scheduler.event_bus.subscribe().await;
        match action {
            "execute" => {
                within(scheduler.execute_job(
                    claimed.clone(),
                    Arc::new(tokio::sync::Notify::new()),
                    Arc::new(AtomicBool::new(false)),
                ))
                .await
            }
            "complete" => {
                let mut failed = claimed.clone();
                failed.mark_failed("old attempt failed");
                within(scheduler.finish_or_defer(PendingWrite::new(
                    claimed.clone(),
                    failed,
                    Some(ghost_core::event::EventType::JobFailed),
                    None,
                )))
                .await;
            }
            "interrupt" => {
                within(scheduler.interrupt_owned(&claimed, "old attempt interrupted")).await
            }
            "shutdown" => within(scheduler.shutdown()).await,
            _ => unreachable!(),
        }
        within(scheduler.recover_pending()).await;
        assert_eq!(
            serde_json::to_value(store.get(current.id).await.unwrap()).unwrap(),
            serde_json::to_value(current).unwrap(),
            "{action} overwrote changed authority",
        );
        assert_eq!(
            scheduler.active_count().await,
            1,
            "{action} discarded unresolved ownership"
        );
        assert!(
            events.try_recv().is_err(),
            "{action} fabricated a terminal event"
        );
        assert_eq!(fixture.launch_count(), 0, "{action} relaunched effects");
        if action != "shutdown" {
            assert_eq!(scheduler.pending_writes.lock().await.len(), 1);
        }
    }
}

#[test]
fn cancellation_identity_rejects_each_changed_request_field() {
    let original = Job::new(
        JobType::Generate,
        serde_json::json!({"request": "original"}),
    );
    for field in ["id", "type", "created", "input", "description"] {
        let mut changed = original.clone();
        match field {
            "id" => changed.id = JobId::new(),
            "type" => changed.job_type = JobType::Repair,
            "created" => changed.created_at += std::time::Duration::from_secs(1),
            "input" => changed.input = serde_json::json!({"request": "changed"}),
            "description" => changed.description = Some("changed".into()),
            _ => unreachable!(),
        }
        assert!(!same_request(&original, &changed), "{field} was not fenced");
    }
    let mut cancelled = original.clone();
    cancelled.mark_cancelled();
    cancelled.error = Some("cleanup interrupted".into());
    assert!(same_request(&original, &cancelled));
}
