use super::*;
use crate::workflow::{
    final_budget::{BudgetedWorker, Ledger},
    FinalCorrectionLimits,
};
use ghost_core::{
    ids::{JobId, TaskId},
    worker::{NodeBudgets, PermissionSet, RuntimeId, UsageReport},
};
use std::{
    future::{pending, poll_fn},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    task::Poll,
};

const FP: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

struct DropGuard(Arc<AtomicBool>);
impl Drop for DropGuard {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

struct Worker {
    seen: Mutex<Vec<WorkerRequest>>,
    reply: Mutex<Option<Result<WorkerResult>>>,
    dropped: Arc<AtomicBool>,
}
impl Worker {
    fn new(reply: Option<Result<WorkerResult>>) -> Arc<Self> {
        Arc::new(Self {
            seen: Mutex::new(Vec::new()),
            reply: Mutex::new(reply),
            dropped: Arc::new(AtomicBool::new(false)),
        })
    }
}
#[async_trait]
impl SliceWorker for Worker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        self.seen.lock().unwrap().push(req);
        let _guard = DropGuard(self.dropped.clone());
        let reply = self.reply.lock().unwrap().take();
        match reply {
            Some(reply) => reply,
            None => pending().await,
        }
    }
}

fn request() -> WorkerRequest {
    WorkerRequest {
        task_id: TaskId::new(),
        job_id: JobId::new(),
        workspace: "workspace with spaces".into(),
        prompt: "exact\nprompt".into(),
        runtime: RuntimeId::Custom("qualified-adapter".into()),
        model: Some("qualified-model".into()),
        permissions: PermissionSet {
            allowed_tools: vec!["read".into(), "edit".into()],
            network: true,
            extra_write_dirs: vec!["extra directory".into()],
        },
        budgets: NodeBudgets {
            wall_clock_secs: 900,
            stall_timeout_secs: 500,
            max_retries: 7,
        },
        env: [("BROKERED_FIXTURE".into(), "exact value".into())].into(),
    }
}
fn result(exit_code: i32) -> WorkerResult {
    WorkerResult {
        exit_code,
        final_message: Some("informational only".into()),
        event_log: "events.ndjson".into(),
        usage: UsageReport {
            input_tokens: Some(123),
            output_tokens: Some(45),
            cost_usd: Some(0.0),
            wall_secs: Some(0.25),
        },
    }
}
fn limits() -> FinalCorrectionLimits {
    FinalCorrectionLimits {
        max_repairs: 0,
        max_worker_calls: 1,
        final_timeout_secs: 240,
    }
}
fn ledger() -> (tempfile::TempDir, Arc<Mutex<Ledger>>) {
    let dir = tempfile::tempdir().unwrap();
    let ledger = Ledger::create_new(&dir.path().join("calls.json"), FP, limits()).unwrap();
    (dir, Arc::new(Mutex::new(ledger)))
}
fn assert_reserved(dir: &Path, req: &WorkerRequest) {
    let path = dir.join("calls.json");
    let status = Ledger::open_existing(&path, FP, limits()).unwrap().status();
    assert_eq!(status.worker_calls, 1);
    assert_eq!(status.remaining_worker_calls, 0);
    assert!(!status.poisoned);
    let disk: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(
        disk["worker_calls"],
        serde_json::json!([
            {"job_id": req.job_id, "task_id": req.task_id}
        ])
    );
}

#[tokio::test]
async fn caps_only_explicit_budgets_and_preserves_lower_limits() {
    for (wall, stall, capped_wall, capped_stall) in
        [(900, 500, 240, 240), (17, 99, 17, 17), (60, 3, 60, 3)]
    {
        let (dir, ledger) = ledger();
        let inner = Worker::new(Some(Ok(result(0))));
        let limited = LimitedWorker::new(inner.clone());
        assert_eq!(limited.deadline, Duration::from_secs(240));
        let worker = BudgetedWorker::new(Arc::new(limited), ledger);
        let mut req = request();
        req.budgets.wall_clock_secs = wall;
        req.budgets.stall_timeout_secs = stall;
        worker.execute(req.clone()).await.unwrap();
        assert_reserved(dir.path(), &req);
        req.budgets.wall_clock_secs = capped_wall;
        req.budgets.stall_timeout_secs = capped_stall;
        req.budgets.max_retries = 0;
        let seen = inner.seen.lock().unwrap();
        assert_eq!(seen.len(), 1);
        assert_eq!(
            serde_json::to_value(&seen[0]).unwrap(),
            serde_json::to_value(req).unwrap()
        );
    }
}

#[tokio::test]
async fn forwards_success_nonzero_and_inner_error_unchanged() {
    for exit_code in [0, 7] {
        let expected = result(exit_code);
        let inner = Worker::new(Some(Ok(expected.clone())));
        let (dir, ledger) = ledger();
        let worker = BudgetedWorker::new(Arc::new(LimitedWorker::new(inner)), ledger);
        let req = request();
        let actual = worker.execute(req.clone()).await.unwrap();
        assert_eq!(
            serde_json::to_value(actual).unwrap(),
            serde_json::to_value(expected).unwrap()
        );
        assert_reserved(dir.path(), &req);
    }
    let inner = Worker::new(Some(Err(Error::Provider(
        "unchanged provider failure".into(),
    ))));
    let (dir, ledger) = ledger();
    let worker = BudgetedWorker::new(Arc::new(LimitedWorker::new(inner)), ledger);
    let req = request();
    assert!(matches!(worker.execute(req.clone()).await,
        Err(Error::Provider(message)) if message == "unchanged provider failure"));
    assert_reserved(dir.path(), &req);
}

#[tokio::test]
async fn timeout_drops_inner_future_and_keeps_durable_reservation() {
    let inner = Worker::new(None);
    let (dir, ledger) = ledger();
    let mut limited = LimitedWorker::new(inner.clone());
    limited.deadline = Duration::from_millis(10);
    let worker = BudgetedWorker::new(Arc::new(limited), ledger);
    let req = request();
    let outcome = tokio::time::timeout(Duration::from_secs(1), worker.execute(req.clone()))
        .await
        .expect("limited worker did not enforce its deadline");
    assert!(matches!(outcome, Err(Error::Execution(message))
        if message == "known worker deadline exceeded; effects unknown"));
    assert!(inner.dropped.load(Ordering::SeqCst));
    assert_eq!(inner.seen.lock().unwrap().len(), 1);
    assert_reserved(dir.path(), &req);
}

#[tokio::test]
async fn zero_wall_budget_bounds_execution_before_default_deadline() {
    let inner = Worker::new(None);
    let worker = LimitedWorker::new(inner);
    let mut req = request();
    req.budgets.wall_clock_secs = 0;
    let outcome = tokio::time::timeout(Duration::from_secs(1), worker.execute(req))
        .await
        .expect("request wall budget was not used as the deadline");
    assert!(matches!(outcome, Err(Error::Execution(message))
        if message == "known worker deadline exceeded; effects unknown"));
}

#[tokio::test]
async fn cancellation_drops_inner_future_without_refunding_reservation() {
    let inner = Worker::new(None);
    let (dir, ledger) = ledger();
    let worker = BudgetedWorker::new(Arc::new(LimitedWorker::new(inner.clone())), ledger);
    let req = request();
    let mut future = worker.execute(req.clone());
    assert!(
        poll_fn(|cx| Poll::Ready(std::future::Future::poll(future.as_mut(), cx)))
            .await
            .is_pending()
    );
    assert_eq!(inner.seen.lock().unwrap().len(), 1);
    assert!(!inner.dropped.load(Ordering::SeqCst));
    assert_reserved(dir.path(), &req);
    drop(future);
    assert!(inner.dropped.load(Ordering::SeqCst));
    assert_reserved(dir.path(), &req);
}

#[tokio::test]
async fn shared_limited_worker_never_dispatches_after_ledger_exhaustion() {
    let inner = Worker::new(Some(Ok(result(0))));
    let (dir, ledger) = ledger();
    let limited = Arc::new(LimitedWorker::new(inner.clone()));
    let first = BudgetedWorker::new(limited.clone(), ledger.clone());
    let second = BudgetedWorker::new(limited, ledger);
    let req = request();
    first.execute(req.clone()).await.unwrap();
    for worker in [&first, &second] {
        let outcome = tokio::time::timeout(Duration::from_secs(1), worker.execute(request()))
            .await
            .expect("exhausted call reached the pending inner worker");
        assert!(matches!(outcome, Err(Error::Configuration(message))
            if message == "worker-call budget exhausted"));
    }
    assert_eq!(inner.seen.lock().unwrap().len(), 1);
    assert_reserved(dir.path(), &req);
}
