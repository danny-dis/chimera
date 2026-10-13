// custom.rs — Custom agent protocol adapter

use crate::worker::adapter::{KillSwitch, SpawnHandle, WorkerRuntime};
use async_trait::async_trait;
use ghost_core::error::{Error, Result};
use ghost_core::worker::{
    RuntimeCaps, RuntimeId, UsageReport, WorkerEvent, WorkerRequest, WorkerResult,
};
use serde_json::Value;
use std::collections::HashMap;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command as TokioCommand;
use tracing::{info, warn};

/// Custom runtime that spawns an arbitrary executable following the custom agent protocol.
#[derive(Debug, Clone)]
pub struct CustomRuntime {
    /// Registry mapping custom runtime names to (program, args) tuples.
    registry: HashMap<String, (String, Vec<String>)>,
}

impl CustomRuntime {
    /// Create a new custom runtime with the given registry.
    pub fn new(registry: HashMap<String, (String, Vec<String>)>) -> Self {
        Self { registry }
    }

    /// Resolve the executable path for a custom runtime name.
    fn resolve_executable(&self, name: &str) -> Result<(String, Vec<String>)> {
        self.registry.get(name).cloned().ok_or_else(|| {
            Error::Configuration(format!("Custom runtime '{}' not found in registry", name))
        })
    }

    /// Build the stdin JSON payload for the custom agent.
    fn build_stdin_payload(&self, req: &WorkerRequest) -> Result<String> {
        // Serialize WorkerRequest minus env (env goes to child process environment)
        let payload = serde_json::json!({
            "prompt": req.prompt,
            "workspace": req.workspace.to_string_lossy(),
            "permissions": req.permissions,
        });
        serde_json::to_string(&payload).map_err(Error::Serialization)
    }

    /// Parse a line of stdout as a WorkerEvent.
    #[allow(dead_code)]
    fn parse_event_line(&self, line: &str) -> Option<WorkerEvent> {
        if let Ok(event) = serde_json::from_str::<WorkerEvent>(line) {
            return Some(event);
        }

        // If it's JSON but not a known WorkerEvent type, ignore it (not fatal)
        if let Ok(value) = serde_json::from_str::<Value>(line) {
            if value.get("type").is_some() {
                // Unknown event type - ignore silently
                return None;
            }
        }

        // Not JSON - treat as a message event
        Some(WorkerEvent::Message {
            text: line.to_string(),
        })
    }

    /// Check if a line is a "final" message.
    fn is_final_message(&self, line: &str) -> Option<String> {
        if let Ok(value) = serde_json::from_str::<Value>(line) {
            if value.get("type").and_then(|v| v.as_str()) == Some("final") {
                return value
                    .get("message")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
            }
        }
        None
    }
}

#[async_trait]
impl WorkerRuntime for CustomRuntime {
    fn id(&self) -> RuntimeId {
        RuntimeId::Custom("custom".into())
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
        let (program, args) = match self.resolve_executable(&match &req.runtime {
            RuntimeId::Custom(name) => name.clone(),
            _ => {
                return (
                    Box::pin(async move {
                        Err(Error::Configuration(
                            "CustomRuntime only supports RuntimeId::Custom".into(),
                        ))
                    }),
                    SpawnHandle {
                        kill: KillSwitch::default(),
                        pid: None,
                    },
                )
            }
        }) {
            Ok(p) => p,
            Err(e) => {
                return (
                    Box::pin(async move { Err(e) }),
                    SpawnHandle {
                        kill: KillSwitch::default(),
                        pid: None,
                    },
                )
            }
        };

        let stdin_payload = match self.build_stdin_payload(&req) {
            Ok(payload) => payload,
            Err(e) => {
                return (
                    Box::pin(async move { Err(e) }),
                    SpawnHandle {
                        kill: KillSwitch::default(),
                        pid: None,
                    },
                )
            }
        };

        // Create event log file in temp dir
        let job_id_str = req.job_id.to_string();
        let event_log_path =
            std::env::temp_dir().join(format!("ghost-{}-{}.ndjson", job_id_str, req.task_id));

        // Create kill switch
        let (kill_switch, kill_rx) = KillSwitch::new();
        let handle = SpawnHandle {
            kill: kill_switch,
            pid: None, // Will be set after spawn
        };

        let runtime_clone = self.clone();
        let req_workspace = req.workspace.clone();
        let req_env = req.env.clone();

        let future = Box::pin(async move {
            // Build the command with env vars
            let mut cmd = TokioCommand::new(&program);
            cmd.args(&args);
            cmd.stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .kill_on_drop(true)
                .current_dir(&req_workspace);

            // Apply env vars from req.env to child
            for (key, value) in &req_env {
                cmd.env(key, value);
            }

            cmd.env_remove("GHOST_API_TOKEN");
            ghost_process::prepare(&mut cmd);
            // Spawn the child process
            let mut child = cmd
                .spawn()
                .map_err(|e| Error::Execution(format!("Failed to spawn '{}': {}", program, e)))?;

            let mut process_guard =
                ghost_process::ProcessGuard::attach(&child).map_err(Error::Io)?;
            let mut stdin = child
                .stdin
                .take()
                .ok_or_else(|| Error::Execution("Failed to capture stdin".into()))?;
            let stdin_task = tokio::spawn(async move {
                stdin.write_all(stdin_payload.as_bytes()).await?;
                stdin.flush().await
            });
            let _stdin_guard = ghost_process::AbortGuard::new(stdin_task.abort_handle());

            // Set up stdout reading
            let stdout = child
                .stdout
                .take()
                .ok_or_else(|| Error::Execution("Failed to capture stdout".into()))?;
            let mut reader = BufReader::new(stdout).lines();

            // Set up stderr reading (just drain to avoid blocking)
            let stderr = child
                .stderr
                .take()
                .ok_or_else(|| Error::Execution("Failed to capture stderr".into()))?;
            let mut stderr_reader = BufReader::new(stderr).lines();

            // Open event log file for writing
            let mut event_log_file = tokio::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&event_log_path)
                .await
                .map_err(Error::Io)?;

            // Track final message
            let mut final_message = None;

            // Spawn stderr drain task
            let stderr_task = tokio::spawn(async move {
                while let Ok(Some(line)) = stderr_reader.next_line().await {
                    // stderr is logged at trace level to avoid noise
                    tracing::trace!(stderr_bytes = line.len(), "Custom runtime stderr drained");
                }
            });

            let _stderr_guard = ghost_process::AbortGuard::new(stderr_task.abort_handle());
            // Main stdout reading loop with kill signal handling
            let mut kill_rx = kill_rx;
            loop {
                tokio::select! {
                    _ = &mut kill_rx => {
                        warn!("Kill signal received, terminating child process");
                        process_guard.terminate();
                        let _ = child.kill().await;
                        break;
                    }
                    line = reader.next_line() => {
                        match line {
                            Ok(Some(line)) => {
                                // Tee to event log
                                event_log_file.write_all(line.as_bytes()).await.map_err(Error::Io)?;
                                event_log_file.write_all(b"\n").await.map_err(Error::Io)?;
                                event_log_file.flush().await.map_err(Error::Io)?;

                                // Check for final message
                                if let Some(msg) = runtime_clone.is_final_message(&line) {
                                    final_message = Some(msg);
                                    // Don't break - wait for process to exit
                                }
                            }
                            Ok(None) => {
                                // EOF
                                break;
                            }
                            Err(e) => {
                                return Err(Error::Io(e));
                            }
                        }
                    }
                }
            }

            // Wait for child to exit
            let exit_status = child
                .wait()
                .await
                .map_err(|e| Error::Execution(format!("Failed to wait for child: {}", e)))?;
            let exit_code = exit_status.code().unwrap_or(-1);
            process_guard.terminate();
            stdin_task
                .await
                .map_err(|e| Error::Execution(format!("stdin task failed: {e}")))?
                .map_err(Error::Io)?;

            // Wait for stderr drain
            let _ = stderr_task.await;

            // Flush event log
            event_log_file.flush().await.map_err(Error::Io)?;

            let result = WorkerResult {
                exit_code,
                final_message,
                event_log: event_log_path.clone(),
                usage: UsageReport::default(),
            };

            info!(exit_code, event_log = %event_log_path.display(), "Custom runtime completed");
            Ok(result)
        });

        // Note: pid is not set in handle because we can't know it before spawning
        // In a real implementation, we might use a oneshot to send the pid back
        (future, handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::ids::{JobId, TaskId};
    use ghost_core::worker::{NodeBudgets, PermissionSet, RuntimeId};
    use std::collections::HashMap;
    use tempfile::tempdir;

    /// Regression: abandoning a worker future must not leave its direct child running.
    #[tokio::test]
    async fn dropped_worker_future_terminates_direct_child() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("drop_probe.py");
        let ready = dir.path().join("ready");
        let late = dir.path().join("late");
        std::fs::write(&script, "import pathlib,sys,time\nsys.stdin.read()\npathlib.Path('ready').write_text('started')\ntime.sleep(2)\npathlib.Path('late').write_text('orphaned')\n").unwrap();
        let python = if cfg!(windows) { "python" } else { "python3" };
        let mut registry = HashMap::new();
        registry.insert(
            "drop-probe".into(),
            (python.into(), vec![script.to_string_lossy().into_owned()]),
        );
        let runtime = CustomRuntime::new(registry);
        let req = WorkerRequest {
            task_id: TaskId::new(),
            job_id: JobId::new(),
            workspace: dir.path().into(),
            prompt: "fixture".into(),
            runtime: RuntimeId::Custom("drop-probe".into()),
            model: None,
            permissions: PermissionSet::default(),
            budgets: NodeBudgets::default(),
            env: HashMap::new(),
        };
        let (future, handle) = runtime.spawn(req);
        let task = tokio::spawn(future);
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while !ready.exists() {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("worker never started");
        task.abort();
        let _ = task.await;
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        assert!(
            !late.exists(),
            "dropping the runtime future left its child alive"
        );
        drop(handle);
    }

    /// Cross-platform fixture: consume the request before emitting protocol events.
    fn protocol_fixture(script: &str) -> (String, Vec<String>) {
        (
            if cfg!(windows) { "python" } else { "python3" }.into(),
            vec![
                "-c".into(),
                format!("import sys\nsys.stdin.read()\n{script}"),
            ],
        )
    }

    /// A simple test script that outputs NDJSON events and exits successfully.
    fn success_script() -> (String, Vec<String>) {
        protocol_fixture("print('{\"type\":\"started\",\"worker_id\":\"test\",\"model\":null}')\nprint('{\"type\":\"message\",\"text\":\"hello\"}')\nprint('{\"type\":\"finished\",\"exit_code\":0}')")
    }

    /// A test script that exits with a non-zero code.
    fn failing_script() -> (String, Vec<String>) {
        protocol_fixture(
            "print('{\"type\":\"started\",\"worker_id\":\"test\",\"model\":null}')\nsys.exit(3)",
        )
    }

    /// A test script that emits an unknown event type.
    fn unknown_event_script() -> (String, Vec<String>) {
        protocol_fixture("print('{\"type\":\"started\",\"worker_id\":\"test\",\"model\":null}')\nprint('{\"type\":\"unknown_custom_type\",\"data\":\"ignored\"}')\nprint('{\"type\":\"finished\",\"exit_code\":0}')")
    }

    #[tokio::test]
    async fn custom_runtime_success() {
        let mut registry = HashMap::new();
        registry.insert("test-agent".to_string(), success_script());

        let runtime = CustomRuntime::new(registry);
        let dir = tempdir().unwrap();

        let req = WorkerRequest {
            task_id: TaskId::new(),
            job_id: JobId::new(),
            workspace: dir.path().to_path_buf(),
            prompt: "test prompt".into(),
            runtime: RuntimeId::Custom("test-agent".into()),
            model: None,
            permissions: PermissionSet::default(),
            budgets: NodeBudgets::default(),
            env: HashMap::new(),
        };

        let (future, _handle) = runtime.spawn(req);
        let result = future.await.unwrap();

        assert_eq!(result.exit_code, 0);
        assert!(result.event_log.exists());
    }

    #[tokio::test]
    async fn custom_runtime_failure_exit_code() {
        let mut registry = HashMap::new();
        registry.insert("failing-agent".to_string(), failing_script());

        let runtime = CustomRuntime::new(registry);
        let dir = tempdir().unwrap();

        let req = WorkerRequest {
            task_id: TaskId::new(),
            job_id: JobId::new(),
            workspace: dir.path().to_path_buf(),
            prompt: "test prompt".into(),
            runtime: RuntimeId::Custom("failing-agent".into()),
            model: None,
            permissions: PermissionSet::default(),
            budgets: NodeBudgets::default(),
            env: HashMap::new(),
        };

        let (future, _handle) = runtime.spawn(req);
        let result = future.await.unwrap();

        assert_eq!(result.exit_code, 3);
        assert!(result.event_log.exists());
    }

    #[tokio::test]
    async fn custom_runtime_unknown_event_ignored() {
        let mut registry = HashMap::new();
        registry.insert("unknown-event-agent".to_string(), unknown_event_script());

        let runtime = CustomRuntime::new(registry);
        let dir = tempdir().unwrap();

        let req = WorkerRequest {
            task_id: TaskId::new(),
            job_id: JobId::new(),
            workspace: dir.path().to_path_buf(),
            prompt: "test prompt".into(),
            runtime: RuntimeId::Custom("unknown-event-agent".into()),
            model: None,
            permissions: PermissionSet::default(),
            budgets: NodeBudgets::default(),
            env: HashMap::new(),
        };

        let (future, _handle) = runtime.spawn(req);
        let result = future.await.unwrap();

        assert_eq!(result.exit_code, 0);
        assert!(result.event_log.exists());
    }
}
