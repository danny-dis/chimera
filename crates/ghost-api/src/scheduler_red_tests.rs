use super::regression_support::{configured, within, FaultStore, Fixture};
use super::*;
#[tokio::test]
async fn graceful_shutdown_must_persist_terminal_state() {
    let fixture = Fixture::new(true);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    let scheduler = configured(fixture.root.path(), store.clone());
    store.create(&fixture.job).await.unwrap();
    assert!(scheduler.claim(fixture.job.clone()).await.unwrap());
    fixture.ready().await;
    within(scheduler.shutdown()).await;
    assert_eq!(
        store.inner.get(fixture.job.id).await.unwrap().status,
        JobStatus::Cancelled
    );
}
