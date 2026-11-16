use ghost_core::{
    job::{Job, JobType},
    ports::JobStore,
};
use ghost_runtime::FileJobStore;

#[tokio::test]
async fn bounded_reads_refuse_count_and_aggregate_bytes_without_capping_legacy_list() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileJobStore::new(dir.path());
    let mut total = 0;
    let mut first = None;
    for _ in 0..3 {
        let job = Job::new(
            JobType::Verify,
            serde_json::json!({"private":"not a console projection"}),
        );
        let data = serde_json::to_vec(&job).unwrap();
        total += data.len();
        first.get_or_insert((job.id, data.len()));
        std::fs::write(dir.path().join(format!("{}.json", job.id)), data).unwrap();
    }
    assert_eq!(
        store.list().await.unwrap().len(),
        3,
        "legacy list must not be silently capped"
    );
    assert!(store.list_bounded(2, total).await.is_err());
    assert!(store.list_bounded(3, total - 1).await.is_err());
    assert_eq!(store.list_bounded(3, total).await.unwrap().len(), 3);
    let (id, len) = first.unwrap();
    assert!(store.get_bounded(id, len - 1).await.is_err());
    assert_eq!(store.get_bounded(id, len).await.unwrap().id, id);
}
