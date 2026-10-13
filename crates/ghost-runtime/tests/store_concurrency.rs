//! RED regressions against the existing JobStore API: no hypothetical CAS method.
//! Each contender runs on a real OS thread with its own Tokio runtime and store.
//! CAS/identity/repair assertions specify desired hardening beyond today's trait.
use ghost_core::job::{Job, JobStatus, JobType};
use ghost_core::ports::JobStore;
use ghost_runtime::FileJobStore;
use std::sync::{mpsc, Arc, Barrier};
use std::thread;
use tokio::runtime::{Builder, Runtime};

fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

fn candidate(base: &Job, writer: usize) -> Job {
    let mut job = base.clone();
    job.description = Some(format!("writer-{writer}"));
    // Widen real filesystem overlap without sleeps or production test hooks.
    job.input = serde_json::json!({"writer": writer, "payload": "x".repeat(512 * 1024)});
    job
}

#[test]
fn concurrent_create_has_exactly_one_winner_and_only_duplicate_losers() {
    const WRITERS: usize = 8;
    for round in 0..8 {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let base = Job::new(JobType::Analyze, serde_json::json!({}));
        let barrier = Arc::new(Barrier::new(WRITERS));
        let threads: Vec<_> = (0..WRITERS)
            .map(|writer| {
                let root = root.clone();
                let job = candidate(&base, writer);
                let barrier = barrier.clone();
                thread::spawn(move || {
                    let rt = runtime();
                    let store = FileJobStore::new(root);
                    barrier.wait();
                    let result = rt.block_on(store.create(&job));
                    (job, result)
                })
            })
            .collect();
        let outcomes: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        let diagnostic: Vec<_> = outcomes
            .iter()
            .map(|(job, result)| format!("{}: {:?}", job.description.as_deref().unwrap(), result))
            .collect();
        let winners: Vec<_> = outcomes
            .iter()
            .filter(|(_, result)| result.is_ok())
            .collect();
        assert_eq!(winners.len(), 1, "round {round}: {diagnostic:?}");
        assert!(
            outcomes.iter().all(|(_, result)| result
                .as_ref()
                .err()
                .map(|e| e.is_validation())
                .unwrap_or(true)),
            "round {round}: racing duplicate create must not fail commit: {diagnostic:?}"
        );
        let persisted = runtime()
            .block_on(FileJobStore::new(&root).get(base.id))
            .unwrap();
        assert_eq!(
            serde_json::to_value(persisted).unwrap(),
            serde_json::to_value(&winners[0].0).unwrap(),
            "round {round}: a losing create overwrote the acknowledged winner"
        );
    }
}

#[test]
fn concurrent_unconditional_updates_do_not_steal_each_others_temp_file() {
    const WRITERS: usize = 8;
    for round in 0..8 {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let base = Job::new(JobType::Analyze, serde_json::json!({}));
        runtime()
            .block_on(FileJobStore::new(&root).create(&base))
            .unwrap();
        let barrier = Arc::new(Barrier::new(WRITERS));
        let threads: Vec<_> = (0..WRITERS)
            .map(|writer| {
                let root = root.clone();
                let job = candidate(&base, writer);
                let barrier = barrier.clone();
                thread::spawn(move || {
                    let rt = runtime();
                    let store = FileJobStore::new(root);
                    barrier.wait();
                    let result = rt.block_on(store.update(&job));
                    (job, result)
                })
            })
            .collect();
        let outcomes: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        let persisted = runtime().block_on(FileJobStore::new(&root).get(base.id));
        assert!(
            persisted.is_ok(),
            "round {round}: concurrent update corrupted record: {persisted:?}"
        );
        let value = serde_json::to_value(persisted.unwrap()).unwrap();
        assert!(
            outcomes
                .iter()
                .any(|(job, result)| result.is_ok() && serde_json::to_value(job).unwrap() == value),
            "round {round}: persisted bytes do not belong to an acknowledged writer"
        );
        let failures: Vec<_> = outcomes
            .iter()
            .filter_map(|(_, r)| r.as_ref().err())
            .collect();
        assert!(failures.is_empty(),
            "round {round}: existing unconditional update contract must serialize valid writes; shared temp collision: {failures:?}");
    }
}

#[test]
fn stale_worker_snapshot_cannot_overwrite_acknowledged_cancellation() {
    // Deterministically order the real race: both workers read Pending, cancellation
    // commits, then the stale worker writes Running. No absent CAS API is called.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    runtime()
        .block_on(FileJobStore::new(&root).create(&job))
        .unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let (committed_tx, committed_rx) = mpsc::channel();
    let cancel_root = root.clone();
    let cancel_barrier = barrier.clone();
    let id = job.id;
    let cancel = thread::spawn(move || {
        let rt = runtime();
        let store = FileJobStore::new(cancel_root);
        let mut snapshot = rt.block_on(store.get(id)).unwrap();
        assert_eq!(snapshot.status, JobStatus::Pending);
        cancel_barrier.wait();
        snapshot.mark_cancelled();
        rt.block_on(store.update(&snapshot)).unwrap();
        committed_tx.send(()).unwrap();
    });
    let stale_root = root.clone();
    let stale = thread::spawn(move || {
        let rt = runtime();
        let store = FileJobStore::new(stale_root);
        let mut snapshot = rt.block_on(store.get(id)).unwrap();
        assert_eq!(snapshot.status, JobStatus::Pending);
        barrier.wait();
        committed_rx.recv().unwrap();
        snapshot.mark_running();
        rt.block_on(store.update(&snapshot))
    });
    cancel.join().unwrap();
    let stale_result = stale.join().unwrap();
    let persisted = runtime()
        .block_on(FileJobStore::new(&root).get(id))
        .unwrap();
    assert_eq!(
        persisted.status,
        JobStatus::Cancelled,
        "stale worker update returned {stale_result:?} and erased durable cancellation"
    );
    assert!(
        stale_result.is_err(),
        "stale transition must be rejected, not acknowledged"
    );
}

#[test]
fn get_rejects_valid_json_whose_embedded_job_id_disagrees_with_filename() {
    let dir = tempfile::tempdir().unwrap();
    let expected = Job::new(JobType::Analyze, serde_json::json!({}));
    let foreign = Job::new(JobType::Verify, serde_json::json!({"foreign": true}));
    std::fs::write(
        dir.path().join(format!("{}.json", expected.id)),
        serde_json::to_vec(&foreign).unwrap(),
    )
    .unwrap();
    let fetched = runtime().block_on(FileJobStore::new(dir.path()).get(expected.id));
    assert!(
        fetched.is_err(),
        "identity-corrupt record accepted for {}: {fetched:?}",
        expected.id
    );
}

#[test]
fn list_surfaces_identity_corruption_instead_of_returning_foreign_job() {
    let dir = tempfile::tempdir().unwrap();
    let expected = Job::new(JobType::Analyze, serde_json::json!({}));
    let foreign = Job::new(JobType::Verify, serde_json::json!({}));
    std::fs::write(
        dir.path().join(format!("{}.json", expected.id)),
        serde_json::to_vec(&foreign).unwrap(),
    )
    .unwrap();
    let listed = runtime().block_on(FileJobStore::new(dir.path()).list());
    assert!(
        listed.is_err(),
        "identity corruption was silently exposed as a valid job: {listed:?}"
    );
}

#[test]
fn ordinary_update_does_not_silently_destroy_corrupt_record_evidence() {
    // New hardening requirement: repair must be explicit, not blind overwrite.
    let dir = tempfile::tempdir().unwrap();
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    let path = dir.path().join(format!("{}.json", job.id));
    let corrupt = b"{truncated durable record";
    std::fs::write(&path, corrupt).unwrap();
    let result = runtime().block_on(FileJobStore::new(dir.path()).update(&job));
    let after = std::fs::read(&path).unwrap();
    assert!(
        result.is_err(),
        "ordinary update acknowledged replacement of corrupt record; evidence preserved: {}",
        after == corrupt
    );
    assert_eq!(
        after, corrupt,
        "failed update must preserve corrupt bytes for diagnosis"
    );
}

#[test]
fn malformed_json_is_already_reported_by_get_and_list_control() {
    let dir = tempfile::tempdir().unwrap();
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    std::fs::write(dir.path().join(format!("{}.json", job.id)), b"{not json").unwrap();
    let rt = runtime();
    let store = FileJobStore::new(dir.path());
    let get_error = rt.block_on(store.get(job.id)).unwrap_err();
    assert!(get_error.to_string().contains("corrupt"));
    let list_error = rt.block_on(store.list()).unwrap_err();
    assert!(list_error.to_string().contains("corrupt"));
}
