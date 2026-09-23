// bridge.rs — Worker bridge: ghost-runtime adapters → engine's SliceWorker
//
// The engine defines SliceWorker (its own trait, decoupled from runtime impl).

use async_trait::async_trait;
use ghost_core::{
    error::Result,
    worker::{WorkerRequest, WorkerResult},
};

/// The engine's worker trait (mirrors ghost_engine::slice::runner::SliceWorker).
/// Kept here so the CLI compiles independently of engine internals.
#[async_trait]
pub trait SliceWorker: Send + Sync {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult>;
}

/// Bridge any ghost-runtime WorkerRuntime adapter into a SliceWorker.
pub struct RuntimeBridge<R: ghost_runtime::worker::WorkerRuntime> {
    pub runtime: R,
}

#[async_trait]
impl<R: ghost_runtime::worker::WorkerRuntime + 'static> SliceWorker for RuntimeBridge<R> {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        let (fut, _handle) = self.runtime.spawn(req);
        fut.await
    }
}

/// Convenience: the NO-OP runtime (zero LLM cost) as a SliceWorker.
pub fn noop_worker() -> impl SliceWorker {
    RuntimeBridge {
        runtime: ghost_runtime::worker::NoopRuntime::new(),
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
