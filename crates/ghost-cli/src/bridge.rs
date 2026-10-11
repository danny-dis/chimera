// bridge.rs — Worker bridge: ghost-runtime adapters → engine's SliceWorker
//
// The engine defines SliceWorker (its own trait, decoupled from runtime impl).

use async_trait::async_trait;
use ghost_core::{
    error::Result,
    worker::{WorkerRequest, WorkerResult},
};

pub use ghost_engine::slice::runner::SliceWorker;

/// Bridge any ghost-runtime WorkerRuntime adapter into a SliceWorker.
pub struct RuntimeBridge<R: ghost_runtime::worker::WorkerRuntime> {
    pub runtime: R,
    pub wall_clock_secs: u64,
}

#[async_trait]
impl<R: ghost_runtime::worker::WorkerRuntime + 'static> SliceWorker for RuntimeBridge<R> {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        let mut budgets = req.budgets.clone();
        budgets.wall_clock_secs = budgets.wall_clock_secs.min(self.wall_clock_secs);
        let supervisor = ghost_runtime::worker::Supervisor::from_budgets(budgets);
        tokio::select! {
            outcome = supervisor.run(&self.runtime, req) => Ok(outcome?.result),
            signal = tokio::signal::ctrl_c() => {
                signal?;
                Err(ghost_core::error::Error::Execution("Run cancelled by operator".into()))
            }
        }
    }
}

/// Convenience: the NO-OP runtime is a test fixture, never an executable CLI choice.
#[cfg(test)]
pub fn noop_worker() -> impl SliceWorker {
    RuntimeBridge {
        runtime: ghost_runtime::worker::NoopRuntime::new(),
        wall_clock_secs: 1800,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::ids::{JobId, TaskId};
    use std::collections::HashMap;

    #[tokio::test]
    async fn noop_bridge_creates_ghost_result_md() {
        let worker = noop_worker();
        let dir = tempfile::tempdir().unwrap();
        let req = WorkerRequest {
            task_id: TaskId::new(),
            job_id: JobId::new(),
            workspace: dir.path().to_path_buf(),
            prompt: "hello".into(),
            runtime: ghost_core::worker::RuntimeId::Custom("noop".into()),
            model: None,
            permissions: Default::default(),
            budgets: Default::default(),
            env: HashMap::new(),
        };
        let result = worker.execute(req).await.unwrap();
        assert_eq!(result.exit_code, 0);
        assert!(dir.path().join("GHOST_RESULT.md").exists());
    }
}
