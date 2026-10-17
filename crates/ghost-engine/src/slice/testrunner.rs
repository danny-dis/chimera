// testrunner.rs - Run the repo's own tests

use crate::slice::shell;
use ghost_core::error::Result;
use ghost_core::runlog::Verdict;
use std::path::Path;
use std::time::Duration;

/// Test execution outcome
#[derive(Debug, Clone)]
pub struct TestOutcome {
    pub verdict: Verdict,
    pub output_tail: String,
}

/// Run tests in the workspace with the given command
pub async fn run_tests(workspace: &Path, command: &str) -> Result<TestOutcome> {
    run_tests_observed(workspace, command)
        .await
        .map(|(outcome, _)| outcome)
}

pub(crate) async fn run_tests_observed(
    workspace: &Path,
    command: &str,
) -> Result<(TestOutcome, bool)> {
    let output = shell::shell_with_timeout(workspace, command, Duration::from_secs(600)).await?;
    let completed = shell::normal_exit_code(&output.status).is_some();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}\n{}", stdout, stderr);
    let output_tail: String = if combined.chars().count() > 2000 {
        combined
            .chars()
            .skip(combined.chars().count() - 2000)
            .collect()
    } else {
        combined.clone()
    };
    let output_tail = output_tail.trim_end().to_string();

    let verdict = if output.status.success() {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    Ok((
        TestOutcome {
            verdict,
            output_tail,
        },
        completed,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn testrunner_pass() {
        let temp_dir = tempdir().unwrap();
        let workspace = temp_dir.path();

        let outcome = run_tests(workspace, "echo hello").await.unwrap();

        assert_eq!(outcome.verdict, Verdict::Pass);
        assert!(outcome.output_tail.contains("hello"));
    }

    #[tokio::test]
    async fn testrunner_fail() {
        let temp_dir = tempdir().unwrap();
        let workspace = temp_dir.path();

        let outcome = run_tests(workspace, "exit 1").await.unwrap();

        assert_eq!(outcome.verdict, Verdict::Fail);
    }

    #[tokio::test]
    async fn testrunner_output_tail_limit() {
        let temp_dir = tempdir().unwrap();
        let workspace = temp_dir.path();

        // Generate more than 2000 chars (printf: no trailing newline, deterministic)
        let long_output = "x".repeat(3000);
        let command = format!("printf '%s' \"{}\"", long_output);

        let outcome = run_tests(workspace, &command).await.unwrap();

        // Tail is bounded to 2000 and is a suffix of the output (exact length
        // varies by trailing-newline handling — that's fine).
        assert!(outcome.output_tail.len() <= 2000);
        assert!(outcome.output_tail.chars().all(|c| c == 'x'));
        assert!(outcome.output_tail.len() >= 1990);
    }
}
