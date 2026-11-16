use super::*;

struct Observer {
    path: PathBuf,
    ledger: Arc<Mutex<Ledger>>,
    calls: AtomicUsize,
    fail: bool,
}
#[async_trait]
impl SliceWorker for Observer {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        assert!(
            self.ledger.try_lock().is_ok(),
            "mutex held across inner execute"
        );
        let reservation = json!({"job_id":req.job_id,"task_id":req.task_id});
        assert!(read(&self.path)["worker_calls"]
            .as_array()
            .unwrap()
            .contains(&reservation));
        self.calls.fetch_add(1, Ordering::SeqCst);
        tokio::task::yield_now().await;
        if self.fail {
            return Err(Error::Provider("real inner failure".into()));
        }
        Ok(WorkerResult {
            exit_code: 7,
            final_message: Some(req.prompt),
            event_log: req.workspace,
            usage: ghost_core::worker::UsageReport {
                input_tokens: Some(123),
                ..Default::default()
            },
        })
    }
}
fn observer(path: &Path, cap: u32, fail: bool) -> Arc<Observer> {
    let ledger = Ledger::create_new(path, FP, limits(cap)).unwrap();
    Arc::new(Observer {
        path: path.into(),
        ledger: Arc::new(Mutex::new(ledger)),
        calls: AtomicUsize::new(0),
        fail,
    })
}

#[tokio::test]
async fn decorator_reserves_before_forwarding_and_preserves_real_result_or_error() {
    for fail in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("calls.json");
        let inner = observer(&path, 1, fail);
        let worker = BudgetedWorker::new(inner.clone(), inner.ledger.clone());
        let result = worker.execute(request(1)).await;
        if fail {
            assert!(
                matches!(result, Err(Error::Provider(message)) if message == "real inner failure")
            );
        } else {
            let result = result.unwrap();
            assert_eq!(result.exit_code, 7);
            assert_eq!(result.final_message.as_deref(), Some("actual-prompt"));
            assert_eq!(result.event_log, PathBuf::from("actual-workspace"));
            assert_eq!(result.usage.input_tokens, Some(123));
        }
        assert!(matches!(
            worker.execute(request(2)).await,
            Err(Error::Configuration(_))
        ));
        assert_eq!(inner.calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            Ledger::open_existing(&path, FP, limits(1))
                .unwrap()
                .status()
                .worker_calls,
            1
        );
    }
}

#[tokio::test]
async fn shared_decorators_cannot_overreserve_concurrent_calls() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    let inner = observer(&path, 2, false);
    let a = BudgetedWorker::new(inner.clone(), inner.ledger.clone());
    let b = BudgetedWorker::new(inner.clone(), inner.ledger.clone());
    let (one, two, three) = tokio::join!(
        a.execute(request(1)),
        b.execute(request(2)),
        a.execute(request(3))
    );
    assert_eq!([one, two, three].iter().filter(|r| r.is_ok()).count(), 2);
    assert_eq!(inner.calls.load(Ordering::SeqCst), 2);
    assert_eq!(read(&path)["worker_calls"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn duplicate_or_unknown_publication_never_forwards() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    let inner = observer(&path, 3, false);
    let worker = BudgetedWorker::new(inner.clone(), inner.ledger.clone());
    worker.execute(request(1)).await.unwrap();
    assert!(worker.execute(request(1)).await.is_err());
    let faulted = Ledger::open_existing_with_publisher(&path, FP, limits(3), fail_after).unwrap();
    let worker = BudgetedWorker::new(inner.clone(), Arc::new(Mutex::new(faulted)));
    assert!(worker.execute(request(2)).await.is_err());
    assert!(worker.execute(request(3)).await.is_err());
    assert_eq!(inner.calls.load(Ordering::SeqCst), 1);
    assert_eq!(read(&path)["worker_calls"].as_array().unwrap().len(), 2);
}
