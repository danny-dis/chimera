// noop.rs — NO-OP worker runtime for testing

use crate::worker::adapter::{KillSwitch, SpawnHandle, WorkerRuntime};
use async_trait::async_trait;
use ghost_core::error::{Error, Result};
use ghost_core::worker::{RuntimeCaps, RuntimeId, WorkerRequest, WorkerResult, UsageReport};
use tokio::fs;
use tokio::time::{sleep, Duration};
use tracing::info;

/// NO-OP worker runtime that performs a trivial deterministic action.
/// Used for E2E testing without LLM cost.
#[derive(Debug, Clone)]
pub struct NoopRuntime;

impl NoopRuntime {
    /// Create a new NO-OP runtime.
    pub fn new() -> Self {
        Self
    }
}

impl Default for NoopRuntime {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl WorkerRuntime for NoopRuntime {
    fn id(&self) -> RuntimeId {
        RuntimeId::Custom("noop".into())
    }

    fn capabilities(&self) -> RuntimeCaps {
        RuntimeCaps::default()
    }

    fn spawn(
        &self,
        req: WorkerRequest,
    ) -> (
        std::pin::Pin<Box<dyn std::future::Future<Output = Result<WorkerResult>> + Send>>,
        SpawnHandle,
    ) {
        let workspace = req.workspace.clone();
        let prompt = req.prompt.clone();
        let job_id = req.job_id;

        let (kill_switch, _kill_rx) = KillSwitch::new();
        let handle = SpawnHandle {
            kill: kill_switch,
            pid: None,
        };

        let future = Box::pin(async move {
            // Create event log file in temp dir
            let event_log_path = std::env::temp_dir()
                .join(format!("ghost-{}-{}.ndjson", job_id, 0));

            // Create an empty event log file
            fs::File::create(&event_log_path).await
                .map_err(|e| Error::Io(e))?;

            // Write the GHOST_RESULT.md file with the prompt text
            let result_file = workspace.join("GHOST_RESULT.md");
            fs::write(&result_file, prompt).await
                .map_err(|e| Error::Execution(format!("Failed to write GHOST_RESULT.md: {}", e)))?;

            // Wait 10ms as specified
            sleep(Duration::from_millis(10)).await;

            let result = WorkerResult {
                exit_code: 0,
                final_message: Some("noop complete".into()),
                event_log: event_log_path.clone(),
                usage: UsageReport::default(),
            };

            info!(workspace = %workspace.display(), "Noop runtime completed");
            Ok(result)
        });

        (future, handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::worker::{NodeBudgets, PermissionSet, RuntimeId};
    use ghost_core::ids::{JobId, TaskId};
    use std::collections::HashMap;
    use tempfile::tempdir;

    #[tokio::test]
    async fn noop_runtime_creates_result_file() {
        let runtime = NoopRuntime::new();
        let dir = tempdir().unwrap();

        let req = WorkerRequest {
            task_id: TaskId::new(),
            job_id: JobId::new(),
            workspace: dir.path().to_path_buf(),
            prompt: "test prompt content".into(),
            runtime: RuntimeId::Custom("noop".into()),
            model: None,
            permissions: PermissionSet::default(),
            budgets: NodeBudgets::default(),
            env: HashMap::new(),
        };

        let (future, _handle) = runtime.spawn(req);
        let result = future.await.unwrap();

        assert_eq!(result.exit_code, 0);
        assert_eq!(result.final_message, Some("noop complete".into()));
        assert!(result.event_log.exists());

        // Check that GHOST_RESULT.md was created with the prompt content
        let result_file = dir.path().join("GHOST_RESULT.md");
        assert!(result_file.exists());
        let content = fs::read_to_string(&result_file).await.unwrap();
        assert_eq!(content, "test prompt content");
    }

    #[tokio::test]
    async fn noop_runtime_id_is_noop() {
        let runtime = NoopRuntime::new();
        assert_eq!(runtime.id(), RuntimeId::Custom("noop".into()));
    }
}