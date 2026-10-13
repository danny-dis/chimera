use super::regression_support::{configured, within, FaultStore, Fixture, Gate};
use super::*;
use ghost_core::event::EventType;

#[tokio::test]
async fn shutdown_without_api_cancel_is_durable_and_retains_cleanup_evidence() {
    let fixture = Fixture::new(true);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    let sched = configured(fixture.root.path(), store.clone());
    store.create(&fixture.job).await.unwrap();
    assert!(sched.claim(fixture.job.clone()).await.unwrap());
    fixture.ready().await;
    within(sched.shutdown()).await;
    let current = store.inner.get(fixture.job.id).await.unwrap();
    assert_eq!(current.status, JobStatus::Cancelled);
    let result = current.result.expect("shutdown dropped retained evidence");
    assert_eq!(result["capture_status"], "captured");
    assert!(result["patch"]
        .as_str()
        .is_some_and(|p| std::path::Path::new(p).is_file()));
    assert_eq!(fixture.launch_count(), 1);
    assert_eq!(sched.active_count().await, 0);
    assert!(
        sched.tasks.lock().await.is_empty(),
        "shutdown left an execution task unjoined"
    );
    let stopped = std::fs::read(&fixture.heartbeat).unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(
        std::fs::read(&fixture.heartbeat).unwrap(),
        stopped,
        "worker survived shutdown"
    );
}

async fn claim_shutdown_interleaving(after_cas: bool) {
    let fixture = Fixture::new(false);
    let claim_gate = Arc::new(Gate::new());
    let read_gate = Arc::new(Gate::new());
    let mut faults = FaultStore::new(fixture.root.path());
    faults.claim_gate = Some((claim_gate.clone(), after_cas));
    faults.read_gate = Some(read_gate.clone());
    let store = Arc::new(faults);
    let sched = configured(fixture.root.path(), store.clone());
    store.create(&fixture.job).await.unwrap();
    let claimant = {
        let sched = sched.clone();
        let job = fixture.job.clone();
        tokio::spawn(async move { sched.claim(job).await })
    };
    within(claim_gate.entered.notified()).await;
    let stopper = {
        let sched = sched.clone();
        tokio::spawn(async move { sched.shutdown().await })
    };
    tokio::task::yield_now().await;
    assert!(
        !stopper.is_finished(),
        "shutdown crossed a half-registered claim"
    );
    claim_gate.release.add_permits(1);
    assert!(within(claimant).await.unwrap().unwrap());
    within(read_gate.entered.notified()).await;
    within(async {
        while !sched.shutdown.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
        while store.inner.get(fixture.job.id).await.unwrap().status != JobStatus::Cancelled {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert!(
        !stopper.is_finished(),
        "shutdown returned before joining the blocked execution"
    );
    assert_eq!(
        sched.active_count().await,
        1,
        "blocked attempt lost local ownership"
    );
    read_gate.release.add_permits(1);
    within(stopper).await.unwrap();
    assert_eq!(
        store.inner.get(fixture.job.id).await.unwrap().status,
        JobStatus::Cancelled
    );
    assert_eq!(
        fixture.launch_count(),
        0,
        "cancelled claim entered worker execution"
    );
    assert_eq!(sched.active_count().await, 0);
    assert!(sched.tasks.lock().await.is_empty());
    let another = Job::new(fixture.job.job_type, fixture.job.input.clone());
    store.create(&another).await.unwrap();
    assert!(
        !sched.claim(another.clone()).await.unwrap(),
        "post-stop claim spawned work"
    );
    assert_eq!(
        store.inner.get(another.id).await.unwrap().status,
        JobStatus::Pending
    );
}

#[tokio::test]
async fn shutdown_serializes_claim_before_durable_cas() {
    claim_shutdown_interleaving(false).await;
}
#[tokio::test]
async fn shutdown_serializes_claim_after_durable_cas() {
    claim_shutdown_interleaving(true).await;
}

#[tokio::test]
async fn one_post_claim_read_fault_recovers_without_relaunch() {
    let fixture = Fixture::new(false);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    store.read_faults.store(1, Ordering::SeqCst);
    let sched = configured(fixture.root.path(), store.clone());
    store.create(&fixture.job).await.unwrap();
    assert!(sched.claim(fixture.job.clone()).await.unwrap());
    within(async {
        loop {
            if sched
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
    let terminal = store.inner.get(fixture.job.id).await.unwrap();
    assert_eq!(terminal.status, JobStatus::Failed);
    assert!(terminal.result.is_some());
    within(sched.shutdown()).await;
    assert_eq!(fixture.launch_count(), 1);
}

#[tokio::test]
async fn one_finalize_cas_fault_recovers_without_relaunch() {
    let fixture = Fixture::new(false);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    store.finalize_faults.store(1, Ordering::SeqCst);
    let sched = configured(fixture.root.path(), store.clone());
    let mut job = fixture.job.clone();
    job.mark_running();
    store.create(&job).await.unwrap();
    within(sched.execute_job(
        job.clone(),
        Arc::new(tokio::sync::Notify::new()),
        Arc::new(AtomicBool::new(false)),
    ))
    .await;
    let terminal = store.inner.get(job.id).await.unwrap();
    assert_eq!(terminal.status, JobStatus::Failed);
    assert!(terminal.result.is_some());
    assert_eq!(fixture.launch_count(), 1);
    assert_eq!(store.finalize_calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn exhausted_finalize_retries_recover_on_tick_without_worker_reexecution() {
    let fixture = Fixture::new(false);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    store.finalize_faults.store(3, Ordering::SeqCst);
    let sched = configured(fixture.root.path(), store.clone());
    store.create(&fixture.job).await.unwrap();
    assert!(sched.claim(fixture.job.clone()).await.unwrap());
    within(async {
        while sched.pending_writes.lock().await.is_empty() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(
        store.inner.get(fixture.job.id).await.unwrap().status,
        JobStatus::Running
    );
    assert_eq!(
        sched.active_count().await,
        1,
        "storage error discarded local ownership"
    );
    within(sched.tick()).await;
    assert_eq!(
        store.inner.get(fixture.job.id).await.unwrap().status,
        JobStatus::Failed
    );
    assert_eq!(fixture.launch_count(), 1);
    assert_eq!(sched.active_count().await, 0);
    assert!(sched.pending_writes.lock().await.is_empty());
    within(sched.shutdown()).await;
}

#[tokio::test]
async fn cancellation_during_finalize_retry_wins_and_publishes_no_failure() {
    let fixture = Fixture::new(false);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    store.finalize_faults.store(1, Ordering::SeqCst);
    store.cancel_on_fault.store(true, Ordering::SeqCst);
    let bus = Arc::new(ghost_runtime::InMemoryEventBus::new(32));
    let mut events = bus.subscribe().await;
    let sched = Scheduler::new(
        store.clone(),
        Arc::new(ghost_runtime::LocalWorkspaceManager::new(
            fixture.root.path().join("workspaces"),
        )),
        bus,
        SchedulerConfig::enabled_with_bounds(1, 4, fixture.root.path().join("runs")).unwrap(),
    );
    let mut job = fixture.job.clone();
    job.mark_running();
    store.create(&job).await.unwrap();
    within(sched.execute_job(
        job.clone(),
        Arc::new(tokio::sync::Notify::new()),
        Arc::new(AtomicBool::new(false)),
    ))
    .await;
    let terminal = store.inner.get(job.id).await.unwrap();
    assert_eq!(terminal.status, JobStatus::Cancelled);
    assert!(
        terminal.result.is_some(),
        "lost-cancel race dropped evidence"
    );
    assert_eq!(fixture.launch_count(), 1);
    while let Ok(event) = events.try_recv() {
        assert!(!matches!(
            event.event_type,
            EventType::JobFailed | EventType::JobCompleted
        ));
    }
}

#[test]
fn exceptional_result_omits_patch_without_readable_captured_metadata() {
    let root = tempfile::tempdir().unwrap();
    let sched = configured(root.path(), Arc::new(FaultStore::new(root.path())));
    std::fs::create_dir_all(&sched.config.runs_dir).unwrap();
    let id = JobId::new();
    let log = sched.config.runs_dir.join(format!("{id}.jsonl"));
    std::fs::write(&log, "").unwrap();
    std::fs::write(log.with_extension("patch"), "obsolete patch").unwrap();
    for metadata in [
        None,
        Some("not json"),
        Some("{\"status\":\"capture_failed\",\"capture_error\":\"quarantine failed\"}"),
    ] {
        if let Some(metadata) = metadata {
            std::fs::write(log.with_extension("terminal.json"), metadata).unwrap();
        }
        let result = sched.retained_result(id, "fail").unwrap();
        assert!(
            result.get("patch").is_none(),
            "advertised obsolete canonical patch"
        );
        assert_ne!(result["capture_status"], "captured");
    }
}

#[test]
fn exceptional_result_exposes_patch_only_with_captured_metadata() {
    let root = tempfile::tempdir().unwrap();
    let sched = configured(root.path(), Arc::new(FaultStore::new(root.path())));
    std::fs::create_dir_all(&sched.config.runs_dir).unwrap();
    let id = JobId::new();
    let log = sched.config.runs_dir.join(format!("{id}.jsonl"));
    let patch = log.with_extension("patch");
    std::fs::write(&log, "").unwrap();
    std::fs::write(&patch, "current patch").unwrap();
    std::fs::write(
        log.with_extension("terminal.json"),
        "{\"status\":\"captured\"}",
    )
    .unwrap();
    let result = sched.retained_result(id, "fail").unwrap();
    assert_eq!(result["capture_status"], "captured");
    assert_eq!(
        std::path::PathBuf::from(result["patch"].as_str().unwrap()),
        std::path::absolute(patch).unwrap()
    );
}

#[tokio::test]
async fn shutdown_aborts_and_joins_overdue_cleanup_with_truthful_incomplete_result() {
    struct Dropped(Arc<AtomicBool>);
    impl Drop for Dropped {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(FaultStore::new(root.path()));
    let sched = configured(root.path(), store.clone());
    let mut job = Job::new(ghost_core::job::JobType::Generate, serde_json::json!({}));
    job.mark_running();
    store.create(&job).await.unwrap();
    let dropped = Arc::new(AtomicBool::new(false));
    let guard = Dropped(dropped.clone());
    sched.running.lock().await.insert(
        job.id,
        RunningEntry {
            claimed: job.clone(),
            cancel: Arc::new(tokio::sync::Notify::new()),
            cancelled: Arc::new(AtomicBool::new(false)),
        },
    );
    let handle = tokio::spawn(async move {
        let _guard = guard;
        std::future::pending::<()>().await;
    });
    sched.tasks.lock().await.insert(job.id, handle);
    within(sched.shutdown()).await;
    assert!(
        dropped.load(Ordering::SeqCst),
        "overdue task was not aborted and joined"
    );
    assert!(sched.tasks.lock().await.is_empty());
    assert_eq!(sched.active_count().await, 0);
    let current = store.inner.get(job.id).await.unwrap();
    assert_eq!(current.status, JobStatus::Cancelled);
    let result = current.result.unwrap();
    assert_eq!(result["capture_status"], "incomplete");
    assert_eq!(result["interrupted"], true);
    assert!(result.get("patch").is_none());
}

#[tokio::test]
async fn successful_completed_snapshot_retries_cas_and_preserves_committed_terminals() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(FaultStore::new(root.path()));
    let sched = configured(root.path(), store.clone());
    let mut expected = Job::new(ghost_core::job::JobType::Generate, serde_json::json!({}));
    expected.mark_running();
    store.create(&expected).await.unwrap();
    let mut replacement = expected.clone();
    replacement.mark_succeeded(
        serde_json::json!({"verdict":"pass", "proof":"retained-completed-snapshot"}),
    );
    store.finalize_faults.store(1, Ordering::SeqCst);
    sched
        .finish_or_defer(PendingWrite::new(
            expected.clone(),
            replacement.clone(),
            Some(EventType::JobCompleted),
            None,
        ))
        .await;
    assert_eq!(
        store.inner.get(expected.id).await.unwrap().status,
        JobStatus::Succeeded
    );
    assert_eq!(store.finalize_calls.load(Ordering::SeqCst), 2);
    let mut stale_failure = expected.clone();
    stale_failure.mark_failed("must not overwrite winner");
    sched
        .finish_or_defer(PendingWrite::new(
            expected.clone(),
            stale_failure,
            Some(EventType::JobFailed),
            None,
        ))
        .await;
    assert_eq!(
        serde_json::to_value(store.inner.get(expected.id).await.unwrap()).unwrap(),
        serde_json::to_value(replacement).unwrap()
    );
    within(sched.shutdown()).await;
    assert_eq!(
        store.inner.get(expected.id).await.unwrap().status,
        JobStatus::Succeeded
    );
}

#[tokio::test]
async fn exhausted_initial_read_retries_fail_without_launch_and_keep_recovery_snapshot() {
    let fixture = Fixture::new(false);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    // Three guard reads and three readbacks after failed finalization.
    store.read_faults.store(6, Ordering::SeqCst);
    store.finalize_faults.store(3, Ordering::SeqCst);
    let sched = configured(fixture.root.path(), store.clone());
    store.create(&fixture.job).await.unwrap();
    assert!(sched.claim(fixture.job.clone()).await.unwrap());
    within(async {
        while sched.pending_writes.lock().await.is_empty() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(sched.active_count().await, 1);
    assert_eq!(fixture.launch_count(), 0);
    within(sched.tick()).await;
    let current = store.inner.get(fixture.job.id).await.unwrap();
    assert_eq!(current.status, JobStatus::Failed);
    assert!(current.error.unwrap().contains("not re-executed"));
    assert_eq!(fixture.launch_count(), 0);
    within(sched.shutdown()).await;
}
