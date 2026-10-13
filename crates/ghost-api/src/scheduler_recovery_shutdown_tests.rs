use super::regression_support::{configured, within, FaultStore, Fixture};
use super::*;

#[tokio::test]
async fn shutdown_merge_retains_completed_evidence_after_storage_recovers() {
    let fixture = Fixture::new(false);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    store.finalize_faults.store(3, Ordering::SeqCst);
    let scheduler = configured(fixture.root.path(), store.clone());
    store.create(&fixture.job).await.unwrap();
    assert!(scheduler.claim(fixture.job.clone()).await.unwrap());
    within(async {
        loop {
            if scheduler
                .tasks
                .lock()
                .await
                .get(&fixture.job.id)
                .is_some_and(|h| h.is_finished())
            {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(
        store.inner.get(fixture.job.id).await.unwrap().status,
        JobStatus::Running
    );
    assert_eq!(scheduler.pending_writes.lock().await.len(), 1);
    let original_evidence = scheduler.retained_result(fixture.job.id, "fail").unwrap();
    assert_eq!(fixture.launch_count(), 1);
    store.cancel_faults.store(3, Ordering::SeqCst);
    within(scheduler.shutdown()).await;
    let current = store.inner.get(fixture.job.id).await.unwrap();
    assert_eq!(current.status, JobStatus::Cancelled);
    assert_eq!(
        current.result,
        Some(original_evidence),
        "shutdown lost completed evidence references"
    );
    assert!(
        current.error.unwrap().contains("execution error"),
        "shutdown lost completed error"
    );
    assert_eq!(
        fixture.launch_count(),
        1,
        "persistence recovery relaunched the worker"
    );
    assert_eq!(scheduler.active_count().await, 0);
    assert!(scheduler.pending_writes.lock().await.is_empty());
}
