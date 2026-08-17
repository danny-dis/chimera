// process.rs - Process execution

use ghost_core::error::{Error, Result};
use ghost_core::ports::{Command, ExecutionResult, Executor};
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command as TokioCommand;
use tokio::time::{timeout, Duration};
use tracing::{debug, info, warn};

/// Local process executor
#[derive(Debug, Clone)]
pub struct LocalProcessExecutor;

impl LocalProcessExecutor {
    /// Create a new local process executor
    pub fn new() -> Self {
        Self
    }
}

impl Default for LocalProcessExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl Executor for LocalProcessExecutor {
    async fn execute(&self, command: &Command) -> Result<ExecutionResult> {
        let program = &command.program;
        let args = &command.args;
        debug!(program, args = ?args, "Executing command");

        let mut cmd = TokioCommand::new(program);
        cmd.args(args);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        if let Some(ref dir) = command.working_dir {
            cmd.current_dir(dir);
        }

        for (key, value) in &command.env {
            cmd.env(key, value);
        }

        let start = std::time::Instant::now();

        let output = if let Some(secs) = command.timeout_seconds {
            match timeout(Duration::from_secs(secs), cmd.output()).await {
                Ok(result) => result,
                Err(_) => {
                    warn!(program, args = ?args, "Command timed out");
                    return Err(Error::Execution(format!(
                        "Command '{}' timed out after {} seconds",
                        program, secs
                    )));
                }
            }
        } else {
            cmd.output().await
        };

        let output = output.map_err(|e| {
            Error::Execution(format!("Failed to execute '{}': {}", program, e))
        })?;

        let duration = start.elapsed();

        let result = ExecutionResult {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
            duration_ms: duration.as_millis() as u64,
        };

        info!(
            program,
            exit_code = result.exit_code,
            duration_ms = result.duration_ms,
            "Command completed"
        );

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn execute_echo_command() {
        let executor = LocalProcessExecutor::new();
        let result = executor
            .execute(&Command::new("echo").arg("hello world"))
            .await
            .unwrap();

        assert!(result.success());
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.contains("hello world"));
    }

    #[tokio::test]
    async fn execute_with_working_dir() {
        let executor = LocalProcessExecutor::new();
        let result = executor
            .execute(&Command::new("pwd").working_dir("/tmp"))
            .await
            .unwrap();

        assert!(result.success());
        assert!(result.stdout.contains("tmp"));
    }

    #[tokio::test]
    async fn execute_with_env() {
        let executor = LocalProcessExecutor::new();
        let result = executor
            .execute(
                &Command::new("sh")
                    .arg("-c")
                    .arg("echo $TEST_VAR")
                    .env("TEST_VAR", "test_value"),
            )
            .await
            .unwrap();

        assert!(result.success());
        assert!(result.stdout.contains("test_value"));
    }

    #[tokio::test]
    async fn execute_invalid_command_returns_error() {
        let executor = LocalProcessExecutor::new();
        let result = executor.execute(&Command::new("nonexistent_command_xyz")).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn execute_failing_command_returns_nonzero_exit() {
        let executor = LocalProcessExecutor::new();
        let result = executor
            .execute(&Command::new("sh").arg("-c").arg("exit 42"))
            .await
            .unwrap();

        assert!(!result.success());
        assert_eq!(result.exit_code, 42);
    }
}
