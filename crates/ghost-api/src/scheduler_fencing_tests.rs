use super::regression_support::{configured, within, FaultStore};
use super::*;
use ghost_core::job::JobType;

#[tokio::test]
async fn stale_completion_cannot_rebase_onto_changed_running_snapshot() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(FaultStore::new(root.path()));
    let scheduler = configured(root.path(), store.clone());
    let mut claimed = Job::new(
        JobType::Generate,
        serde_json::json!({"request": "original"}),
    );
    claimed.mark_running();
    store.create(&claimed).await.unwrap();
    let mut current = claimed.clone();
    current.input = serde_json::json!({"request": "replacement"});
    store.update(&current).await.unwrap();
    let mut completed = claimed.clone();
    completed.mark_succeeded(serde_json::json!({"proof": "old attempt"}));
    within(scheduler.finish_or_defer(PendingWrite::new(
        claimed,
        completed,
        Some(ghost_core::event::EventType::JobCompleted),
        None,
    )))
    .await;
    assert_eq!(
        serde_json::to_value(store.get(current.id).await.unwrap()).unwrap(),
        serde_json::to_value(&current).unwrap(),
        "stale completion overwrote the current running snapshot"
    );
    assert_eq!(scheduler.pending_writes.lock().await.len(), 1);
    within(scheduler.recover_pending()).await;
    assert_eq!(
        serde_json::to_value(store.get(current.id).await.unwrap()).unwrap(),
        serde_json::to_value(current).unwrap()
    );
}

struct ChangedClaim {
    _root: tempfile::TempDir,
    store: Arc<FaultStore>,
    scheduler: Arc<Scheduler>,
    claimed: Job,
    current: Job,
}
impl ChangedClaim {
    async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let store = Arc::new(FaultStore::new(root.path()));
        let scheduler = configured(root.path(), store.clone());
        let mut claimed = Job::new(JobType::Generate, serde_json::json!({"request": "old"}));
        claimed.mark_running();
        store.create(&claimed).await.unwrap();
        let mut current = claimed.clone();
        current.input = serde_json::json!({"request": "new"});
        store.update(&current).await.unwrap();
        Self {
            _root: root,
            store,
            scheduler,
            claimed,
            current,
        }
    }
    async fn assert_unchanged(&self) {
        assert_eq!(
            serde_json::to_value(self.store.get(self.current.id).await.unwrap()).unwrap(),
            serde_json::to_value(&self.current).unwrap(),
            "stale owner changed authoritative bytes"
        );
    }
}

#[tokio::test]
async fn stale_shutdown_cannot_cancel_changed_running_snapshot() {
    let case = ChangedClaim::new().await;
    case.scheduler.running.lock().await.insert(
        case.claimed.id,
        RunningEntry {
            claimed: case.claimed.clone(),
            cancel: Arc::new(tokio::sync::Notify::new()),
            cancelled: Arc::new(AtomicBool::new(false)),
        },
    );
    within(case.scheduler.shutdown()).await;
    case.assert_unchanged().await;
}

#[tokio::test]
async fn stale_interruption_cannot_fail_changed_running_snapshot() {
    let case = ChangedClaim::new().await;
    within(
        case.scheduler
            .interrupt_owned(&case.claimed, "old owner interrupted"),
    )
    .await;
    case.assert_unchanged().await;
    assert_eq!(case.scheduler.pending_writes.lock().await.len(), 1);
}

#[tokio::test]
async fn cancellation_of_changed_request_cannot_receive_stale_evidence() {
    let mut case = ChangedClaim::new().await;
    case.current.mark_cancelled();
    case.store.update(&case.current).await.unwrap();
    let mut completed = case.claimed.clone();
    completed.mark_failed("old owner failed");
    within(case.scheduler.finish_or_defer(PendingWrite::new(
        case.claimed.clone(),
        completed,
        None,
        Some(serde_json::json!({"proof": "old request"})),
    )))
    .await;
    case.assert_unchanged().await;
    assert_eq!(case.scheduler.pending_writes.lock().await.len(), 1);
}

#[tokio::test]
async fn stale_preexecution_claim_never_launches_original_worker() {
    let fixture = super::regression_support::Fixture::new(false);
    let store = Arc::new(FaultStore::new(fixture.root.path()));
    let scheduler = configured(fixture.root.path(), store.clone());
    let mut claimed = fixture.job.clone();
    claimed.mark_running();
    store.create(&claimed).await.unwrap();
    let mut current = claimed.clone();
    current.input["runtime"] = serde_json::json!("custom:replacement");
    store.update(&current).await.unwrap();
    within(scheduler.execute_job(
        claimed,
        Arc::new(tokio::sync::Notify::new()),
        Arc::new(AtomicBool::new(false)),
    ))
    .await;
    assert_eq!(
        fixture.launch_count(),
        0,
        "stale claim launched its old worker"
    );
    assert_eq!(
        serde_json::to_value(store.get(current.id).await.unwrap()).unwrap(),
        serde_json::to_value(current).unwrap()
    );
    assert_eq!(scheduler.pending_writes.lock().await.len(), 1);
}

#[tokio::test]
async fn consumed_notification_cannot_clear_persistent_worker_cancellation() {
    use ghost_core::worker::{PermissionSet, WorkerRequest};
    use ghost_engine::slice::runner::SliceWorker;
    let root = tempfile::tempdir().unwrap();
    let marker = root.path().join("launched");
    let script = root.path().join("worker.py");
    std::fs::write(&script, "import json,sys\nfrom pathlib import Path\njson.load(sys.stdin)\nPath('launched').write_text('started')\nprint(json.dumps({'type':'final','message':'done'}))\n").unwrap();
    let cancel = Arc::new(tokio::sync::Notify::new());
    cancel.notify_one();
    cancel.notified().await;
    let bridge = SupervisedBridge {
        runtime: ghost_runtime::CustomRuntime::new(HashMap::from([(
            "fixture".into(),
            ("python".into(), vec![script.to_string_lossy().into_owned()]),
        )])),
        wall_clock_secs: 10,
        cancel,
        cancelled: Arc::new(AtomicBool::new(true)),
    };
    let result = within(bridge.execute(WorkerRequest {
        task_id: ghost_core::ids::TaskId::new(),
        job_id: JobId::new(),
        workspace: root.path().into(),
        prompt: "fixture".into(),
        runtime: RuntimeId::Custom("fixture".into()),
        model: None,
        permissions: PermissionSet::default(),
        budgets: NodeBudgets::default(),
        env: HashMap::new(),
    }))
    .await;
    assert!(
        !marker.exists(),
        "consumed notification allowed worker dispatch"
    );
    assert!(result.unwrap_err().to_string().contains("cancelled"));
}
