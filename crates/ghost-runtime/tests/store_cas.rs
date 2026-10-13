//! Dedicated `compare_and_set` contract tests.
//!
//! Additive coverage only: this file never duplicates or edits
//! `store_concurrency.rs`. Payloads are small on purpose; the stress-shape
//! races live in that file.
use ghost_core::job::{Job, JobStatus, JobType};
use ghost_core::ports::JobStore;
use ghost_runtime::FileJobStore;
use std::sync::{mpsc, Arc, Barrier};
use std::thread;
use tokio::runtime::{Builder, Runtime};

fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

/// A JobStore that does NOT override `compare_and_set`: exercises the trait
/// default, which must explicitly fail instead of emulating CAS via get+update.
struct NoCasStore;

#[async_trait::async_trait]
impl JobStore for NoCasStore {
    async fn create(&self, _job: &Job) -> ghost_core::error::Result<()> {
        Err(ghost_core::error::Error::NotFound("noop".to_string()))
    }
    async fn get(&self, _id: ghost_core::ids::JobId) -> ghost_core::error::Result<Job> {
        Err(ghost_core::error::Error::NotFound("noop".to_string()))
    }
    async fn update(&self, _job: &Job) -> ghost_core::error::Result<()> {
        Err(ghost_core::error::Error::NotFound("noop".to_string()))
    }
    async fn list(&self) -> ghost_core::error::Result<Vec<Job>> {
        Ok(Vec::new())
    }
    async fn delete(&self, _id: ghost_core::ids::JobId) -> ghost_core::error::Result<()> {
        Ok(())
    }
    async fn exists(&self, _id: ghost_core::ids::JobId) -> bool {
        false
    }
}

#[test]
fn default_compare_and_set_explicitly_fails_unsupported() {
    let store = NoCasStore;
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    let mut replacement = job.clone();
    replacement.mark_running();
    let err = runtime()
        .block_on(store.compare_and_set(&job, &replacement))
        .unwrap_err();
    assert!(
        err.is_validation(),
        "default CAS must fail explicitly, got: {err}"
    );
    assert!(
        err.to_string().contains("not supported"),
        "default CAS must say unsupported, got: {err}"
    );
    // And it must not have emulated anything: the dummy store is untouched.
    assert!(!runtime().block_on(store.exists(job.id)));
}

#[test]
fn cas_race_has_exactly_one_winner_and_preserves_it() {
    const WRITERS: usize = 8;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let base = Job::new(JobType::Analyze, serde_json::json!({}));
    runtime()
        .block_on(FileJobStore::new(&root).create(&base))
        .unwrap();
    // Every contender reads the same committed snapshot as `expected`.
    let expected = runtime()
        .block_on(FileJobStore::new(&root).get(base.id))
        .unwrap();
    let barrier = Arc::new(Barrier::new(WRITERS));
    let threads: Vec<_> = (0..WRITERS)
        .map(|writer| {
            let root = root.clone();
            let expected = expected.clone();
            let barrier = barrier.clone();
            thread::spawn(move || {
                let rt = runtime();
                // Separate store instance per contender: cross-instance path.
                let store = FileJobStore::new(root);
                let mut replacement = expected.clone();
                replacement.description = Some(format!("cas-writer-{writer}"));
                barrier.wait();
                let result = rt.block_on(store.compare_and_set(&expected, &replacement));
                (replacement, result)
            })
        })
        .collect();
    let outcomes: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    let wins: Vec<_> = outcomes
        .iter()
        .filter(|(_, r)| matches!(r, Ok(true)))
        .collect();
    assert_eq!(
        wins.len(),
        1,
        "exactly one CAS may win: {:?}",
        outcomes
            .iter()
            .map(|(j, r)| format!("{:?}: {:?}", j.description, r))
            .collect::<Vec<_>>()
    );
    assert!(
        outcomes
            .iter()
            .filter(|(_, r)| matches!(r, Ok(false)))
            .count()
            == WRITERS - 1,
        "losers must observe Ok(false), not errors: {:?}",
        outcomes
            .iter()
            .map(|(j, r)| format!("{:?}: {:?}", j.description, r))
            .collect::<Vec<_>>()
    );
    let persisted = runtime()
        .block_on(FileJobStore::new(&root).get(base.id))
        .unwrap();
    assert_eq!(
        serde_json::to_value(persisted).unwrap(),
        serde_json::to_value(&wins[0].0).unwrap(),
        "persisted state must equal the acknowledged CAS winner"
    );
}

#[test]
fn cas_stale_running_cannot_overwrite_cancellation_across_instances() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    runtime()
        .block_on(FileJobStore::new(&root).create(&job))
        .unwrap();
    let snapshot = runtime()
        .block_on(FileJobStore::new(&root).get(job.id))
        .unwrap();

    // Cancellation commits through CAS on one instance...
    let mut cancelled = snapshot.clone();
    cancelled.mark_cancelled();
    assert!(runtime()
        .block_on(FileJobStore::new(&root).compare_and_set(&snapshot, &cancelled))
        .unwrap());

    // ...so a stale running snapshot from another instance gets Ok(false).
    let mut stale_running = snapshot.clone();
    stale_running.mark_running();
    assert!(!runtime()
        .block_on(FileJobStore::new(&root).compare_and_set(&snapshot, &stale_running))
        .unwrap());

    let persisted = runtime()
        .block_on(FileJobStore::new(&root).get(job.id))
        .unwrap();
    assert_eq!(persisted.status, JobStatus::Cancelled);
}

#[test]
fn cas_ordered_stale_thread_keeps_cancellation() {
    // Deterministic cross-thread ordering through channels, via CAS.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    runtime()
        .block_on(FileJobStore::new(&root).create(&job))
        .unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let (committed_tx, committed_rx) = mpsc::channel();
    let id = job.id;

    let cancel_root = root.clone();
    let cancel_barrier = barrier.clone();
    let cancel = thread::spawn(move || {
        let rt = runtime();
        let store = FileJobStore::new(cancel_root);
        let snapshot = rt.block_on(store.get(id)).unwrap();
        let mut cancelled = snapshot.clone();
        cancelled.mark_cancelled();
        cancel_barrier.wait();
        assert!(rt
            .block_on(store.compare_and_set(&snapshot, &cancelled))
            .unwrap());
        committed_tx.send(snapshot).unwrap();
    });
    let stale_root = root.clone();
    let stale = thread::spawn(move || {
        let rt = runtime();
        let store = FileJobStore::new(stale_root);
        let snapshot = rt.block_on(store.get(id)).unwrap();
        barrier.wait();
        let cancelled_snapshot = committed_rx.recv().unwrap();
        assert_eq!(snapshot.id, cancelled_snapshot.id);
        let mut running = snapshot.clone();
        running.mark_running();
        // Stale expected: must lose without writing.
        rt.block_on(store.compare_and_set(&snapshot, &running))
            .unwrap()
    });
    cancel.join().unwrap();
    let stale_result = stale.join().unwrap();
    assert!(!stale_result);
    let persisted = runtime()
        .block_on(FileJobStore::new(&root).get(id))
        .unwrap();
    assert_eq!(persisted.status, JobStatus::Cancelled);
}

#[test]
fn successful_ops_leave_no_lock_or_temp_debris() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileJobStore::new(dir.path());
    let rt = runtime();
    let job = Job::new(JobType::Verify, serde_json::json!({}));
    rt.block_on(store.create(&job)).unwrap();
    let current = rt.block_on(store.get(job.id)).unwrap();
    let mut running = current.clone();
    running.mark_running();
    rt.block_on(store.update(&running)).unwrap();
    let updated = rt.block_on(store.get(job.id)).unwrap();
    let mut done = updated.clone();
    done.mark_succeeded(serde_json::json!({"ok": true}));
    assert!(rt.block_on(store.compare_and_set(&updated, &done)).unwrap());

    let debris: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with('.'))
        .collect();
    // One permanent coordination inode per job is intentional, not leaked
    // ownership. Removing it would let processes lock different inodes.
    assert_eq!(debris, vec![format!(".{}.lock", job.id)]);
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.path().join(&debris[0]))
        .unwrap();
    lock.try_lock()
        .expect("operation leaked kernel lock ownership");
}
