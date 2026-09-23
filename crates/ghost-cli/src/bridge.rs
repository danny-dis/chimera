// bridge.rs — Worker bridge for the CLI
// TODO(integration): replace with ghost_runtime::worker adapters

use async_trait::async_trait;
use ghost_core::{
    error::Result,
    ids::TaskId,
    worker::{WorkerRequest, WorkerResult, UsageReport},
};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;
use tokio::fs;

// Engine agent's planned trait (defined here for now; will be replaced by ghost_runtime::worker at integration)
#[async_trait]
pub trait SliceWorker: Send + Sync {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult>;
}

/// NO-OP worker for dry-run and testing — writes GHOST_RESULT.md with the prompt
pub struct NoopWorker;

#[async_trait]
impl SliceWorker for NoopWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        // Write GHOST_RESULT.md containing the prompt into req.workspace
        let result_path = req.workspace.join("GHOST_RESULT.md");
        fs::write(&result_path, &req.prompt).await?;

        // Create a temporary event log file
        let event_log = NamedTempFile::new()?;
        let event_log_path = event_log.path().to_path_buf();
        // Write a simple event log
        let events = vec![
            serde_json::json!({"type": "started", "worker_id": "noop", "model": null}),
            serde_json::json!({"type": "message", "text": "noop worker executing"}),
            serde_json::json!({"type": "finished", "exit_code": 0}),
        ];
        let mut content = String::new();
        for event in events {
            content.push_str(&serde_json::to_string(&event)?);
            content.push('\n');
        }
        fs::write(&event_log_path, content).await?;
        // Keep the temp file alive by leaking it (for test purposes)
        std::mem::forget(event_log);

        Ok(WorkerResult {
            exit_code: 0,
            final_message: Some("noop complete".to_string()),
            event_log: event_log_path,
            usage: UsageReport::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::worker::{NodeBudgets, PermissionSet};
    use std::collections::HashMap;

    #[tokio::test]
    async fn noop_worker_creates_ghost_result_md() {
        let temp_dir = tempfile::tempdir().unwrap();
        let worker = NoopWorker;

        let req = WorkerRequest {
            task_id: TaskId::new(),
            job_id: ghost_core::ids::JobId::new(),
            workspace: temp_dir.path().to_path_buf(),
            prompt: "test prompt".to_string(),
            runtime: ghost_core::worker::RuntimeId::Custom("noop".to_string()),
            model: None,
            permissions: PermissionSet::default(),
            budgets: NodeBudgets::default(),
            env: HashMap::new(),
        };

        let result = worker.execute(req).await.unwrap();

        assert_eq!(result.exit_code, 0);
        assert_eq!(result.final_message, Some("noop complete".to_string()));

        // Check GHOST_RESULT.md exists with the prompt
        let result_file = temp_dir.path().join("GHOST_RESULT.md");
        assert!(result_file.exists());
        let content = std::fs::read_to_string(result_file).unwrap();
        assert_eq!(content, "test prompt");
    }
}