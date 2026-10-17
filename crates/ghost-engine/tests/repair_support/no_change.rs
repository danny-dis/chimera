use async_trait::async_trait;
use ghost_core::{
    error::Result,
    worker::{WorkerRequest, WorkerResult},
};
use ghost_engine::{
    slice::runner::SliceWorker,
    workflow::{execute, NodeState},
};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

struct NoopRepairWorker(AtomicUsize);

#[async_trait]
impl SliceWorker for NoopRepairWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
            std::fs::write(req.workspace.join("first.txt"), "wrong\n")?;
        }
        Ok(WorkerResult {
            exit_code: 0,
            final_message: None,
            event_log: req.workspace.join("no-events"),
            usage: Default::default(),
        })
    }
}

#[tokio::test]
async fn noop_repair_stops_before_checks_or_another_worker() {
    let f = crate::repair_fixture(2);
    let marker = f.dir.path().join("global-calls");
    f.edit(|v| {
        v["nodes"][0]["test_command"] = format!(
            "printf x >> '{}'; test \"$(cat first.txt)\" = right",
            marker.to_string_lossy().replace('\\', "/")
        )
        .into();
    });
    let worker = Arc::new(NoopRepairWorker(AtomicUsize::new(0)));
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(
        worker.0.load(Ordering::SeqCst),
        2,
        "no-op repair allowed another worker"
    );
    assert_eq!(
        std::fs::read(&marker).unwrap(),
        b"x",
        "checks ran again on an unchanged repair"
    );
    assert!(matches!(f.state().nodes["first"], NodeState::Failed { .. }));
    assert!(!f.state().accepted);
}
