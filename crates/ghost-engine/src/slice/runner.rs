// runner.rs — THE vertical slice loop:
// spec → worktree → worker → factory-captured diff → tests → repair (max N) → PR + evidence
// The factory NEVER trusts agent prose; the diff is captured by the factory.

use crate::slice::diff::{self, CapturedDiff};
use crate::slice::evidence::EvidenceBundle;
use crate::slice::specparse;
use crate::slice::testrunner::{self, TestOutcome};
use ghost_core::error::{Error, Result};
use ghost_core::ids::{JobId, TaskId};
use ghost_core::runlog::{RunEvent, RunLog, Verdict};
use ghost_core::spec::NLSpec;
use ghost_core::worker::{NodeBudgets, PermissionSet, RuntimeId, WorkerRequest, WorkerResult};
use async_trait::async_trait;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::process::Command;
use tracing::info;

/// The worker abstraction the runner drives. ghost-runtime's adapters
/// implement this via a 5-line bridge at integration time.
#[async_trait]
pub trait SliceWorker: Send + Sync {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult>;
}

pub struct SliceRunnerConfig {
    /// Target repository to modify
    pub repo: PathBuf,
    /// Path to the spec file
    pub spec_path: PathBuf,
    /// How to run the target repo's tests (shell command, executed via bash)
    pub test_command: String,
    /// Which worker runtime id (for logging/requests)
    pub runtime: RuntimeId,
    /// Branch prefix for run branches, e.g. "ghost/"
    pub branch_prefix: String,
    /// Directory for run logs
    pub runs_dir: PathBuf,
}

pub struct SliceRunOutcome {
    pub verdict: Verdict,
    pub pr_url: Option<String>,
    pub run_log_path: PathBuf,
}

/// Build the worker prompt from the spec.
fn build_prompt(spec: &NLSpec, workspace: &std::path::Path, repair_context: Option<&str>) -> String {
    let mut p = String::new();
    p.push_str(&format!("Goal: {}\n\n", spec.description));
    if !spec.constraints.is_empty() {
        p.push_str("Context and constraints:\n");
        for c in &spec.constraints {
            p.push_str(&format!("- {}\n", c));
        }
        p.push('\n');
    }
    if !spec.acceptance_criteria.is_empty() {
        p.push_str("Acceptance criteria (all must be satisfied):\n");
        for c in &spec.acceptance_criteria {
            p.push_str(&format!("- [ ] {}\n", c));
        }
        p.push('\n');
    }
    p.push_str(&format!(
        "Implement the acceptance criteria. Run nothing; the factory runs tests. Work only in this directory: {}\n",
        workspace.display()
    ));
    if let Some(ctx) = repair_context {
        p.push_str(&format!("\nPrevious attempt failed tests. Output:\n{}\nFix the failures.", ctx));
    }
    p
}

async fn run_git(cwd: &std::path::Path, args: &[&str], envs: &[(&str, &str)]) -> Result<std::process::Output> {
    crate::slice::shell::git_env(cwd, args, envs).await
}

/// The slice loop. See docs/PHASE0-VERTICAL-SLICE.md.
pub async fn run(cfg: SliceRunnerConfig, worker: Arc<dyn SliceWorker>) -> Result<SliceRunOutcome> {
    // Direct engine callers must pass the same gate as `ghost run` before any
    // durable state, worktree, or worker is created.
    let spec = specparse::parse(&cfg.spec_path)?;
    let report = crate::slice::intake::validate(&spec);
    if report.blocked() {
        return Err(Error::Validation(report.summary()));
    }

    let job_id = JobId::new();
    let task_id = TaskId::new();

    // 1. Run log
    std::fs::create_dir_all(&cfg.runs_dir)
        .map_err(|e| Error::Io(e))?;
    let run_log = RunLog::new(&cfg.runs_dir, &job_id)?;

    // 2. Spec already parsed and checked above
    let spec_summary = spec.description.chars().take(120).collect::<String>();
    run_log.append(&RunEvent::RunCreated {
        job_id,
        spec_summary: spec_summary.clone(),
    })?;

    // 3. Worktree
    let branch = format!("{}{}", cfg.branch_prefix, job_id);
    let worktree_path = cfg
        .repo
        .parent()
        .unwrap_or(&cfg.repo)
        .join(format!("ghost-run-{}", job_id));
    let wt = worktree_path.to_string_lossy().to_string();
    let out = run_git(&cfg.repo, &["worktree", "add", &wt, "-b", &branch], &[]).await?;
    if !out.status.success() {
        return Err(Error::Execution(format!(
            "git worktree add failed: {}",
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    run_log.append(&RunEvent::WorktreeCreated {
        path: wt.clone(),
        base_branch: "main".to_string(),
    })?;

    // Cleanup guard: always remove the worktree when we're done.
    struct WtGuard<'a> {
        repo: &'a std::path::Path,
        path: String,
    }
    impl Drop for WtGuard<'_> {
        fn drop(&mut self) {
            // Best-effort synchronous cleanup
            let _ = std::process::Command::new("git")
                .args(["worktree", "remove", "--force", &self.path])
                .current_dir(self.repo)
                .output();
        }
    }
    let _guard = WtGuard { repo: &cfg.repo, path: wt.clone() };

    // 4-6. Attempt loop
    let budgets = NodeBudgets::default();
    let max_attempts = 1 + budgets.max_retries;
    let mut last_test_tail = String::new();
    let mut attempts_used: u32 = 0;
    let mut usage = ghost_core::worker::UsageReport::default();
    let mut captured: Option<CapturedDiff> = None;
    let mut passed = false;

    for attempt in 1..=max_attempts {
        attempts_used = attempt;
        run_log.append(&RunEvent::WorkerSpawned {
            task_id,
            runtime: cfg.runtime.to_string(),
            attempt,
        })?;

        let repair_ctx = if attempt == 1 {
            None
        } else {
            Some(last_test_tail.as_str())
        };
        let prompt = build_prompt(&spec, &worktree_path, repair_ctx);

        let req = WorkerRequest {
            task_id,
            job_id,
            workspace: worktree_path.clone(),
            prompt,
            runtime: cfg.runtime.clone(),
            model: None,
            permissions: PermissionSet::default(),
            budgets: budgets.clone(),
            env: std::collections::HashMap::new(),
        };

        let result = match worker.execute(req).await {
            Ok(r) => r,
            Err(e) => {
                run_log.append(&RunEvent::WorkerEvent {
                    attempt,
                    event: ghost_core::worker::WorkerEvent::Error {
                        message: e.to_string(),
                        recoverable: true,
                    },
                })?;
                if attempt < max_attempts {
                    run_log.append(&RunEvent::RepairScheduled {
                        attempt,
                        reason: format!("worker error: {}", e),
                    })?;
                }
                continue;
            }
        };

        run_log.append(&RunEvent::WorkerFinished {
            attempt,
            exit_code: result.exit_code,
        })?;
        if let Some(cost) = result.usage.cost_usd {
            usage.cost_usd = Some(usage.cost_usd.unwrap_or(0.0) + cost);
        }
        if let Some(it) = result.usage.input_tokens {
            usage.input_tokens = Some(usage.input_tokens.unwrap_or(0) + it);
        }
        if let Some(ot) = result.usage.output_tokens {
            usage.output_tokens = Some(usage.output_tokens.unwrap_or(0) + ot);
        }

        // Factory-captured diff
        let diff_result = diff::capture(&worktree_path).await?;
        run_log.append(&RunEvent::DiffCaptured {
            bytes: diff_result.patch.len(),
            files_changed: diff_result.files_changed,
        })?;
        captured = Some(diff_result);

        if captured.as_ref().map(|c| c.patch.is_empty()).unwrap_or(true) {
            let reason = "no changes produced".to_string();
            if attempt < max_attempts {
                run_log.append(&RunEvent::RepairScheduled { attempt, reason })?;
            }
            continue;
        }

        // Tests
        run_log.append(&RunEvent::TestsStarted {
            command: cfg.test_command.clone(),
        })?;
        let outcome: TestOutcome = testrunner::run_tests(&worktree_path, &cfg.test_command).await?;
        run_log.append(&RunEvent::TestsFinished {
            verdict: outcome.verdict,
            output_tail: outcome.output_tail.clone(),
        })?;
        last_test_tail = outcome.output_tail.chars().rev().take(200).collect::<Vec<_>>().into_iter().rev().collect();

        if outcome.verdict == Verdict::Pass {
            passed = true;
            break;
        }
        if attempt < max_attempts {
            run_log.append(&RunEvent::RepairScheduled {
                attempt,
                reason: last_test_tail.clone(),
            })?;
        }
    }

    if !passed {
        run_log.append(&RunEvent::Escalated {
            reason: "tests never passed after all attempts".to_string(),
        })?;
        run_log.append(&RunEvent::RunFinished {
            verdict: Verdict::Escalated,
            pr_url: None,
        })?;
        return Ok(SliceRunOutcome {
            verdict: Verdict::Escalated,
            pr_url: None,
            run_log_path: run_log.path().to_path_buf(),
        });
    }

    // 7. Commit on the branch
    let git_env = [
        ("GIT_AUTHOR_NAME", "ghost-factory"),
        ("GIT_AUTHOR_EMAIL", "ghost@factory.local"),
        ("GIT_COMMITTER_NAME", "ghost-factory"),
        ("GIT_COMMITTER_EMAIL", "ghost@factory.local"),
    ];
    let _ = run_git(&worktree_path, &["add", "-A"], &[]).await?;
    let commit_msg = format!("ghost: {} (job {})", spec_summary, job_id);
    let _ = run_git(&worktree_path, &["commit", "-m", &commit_msg], &git_env).await?;

    // Push (optional — local-only repos skip PR)
    let mut pr_url = None;
    let push = run_git(&worktree_path, &["push", "origin", &branch], &[]).await;
    if push.map(|o| o.status.success()).unwrap_or(false) {
        // Try PR creation via gh (failure is not a run failure)
        let evidence = EvidenceBundle {
            spec_title: spec_summary.clone(),
            acceptance_criteria: spec.acceptance_criteria.clone(),
            diff_files_changed: captured.as_ref().map(|c| c.files_changed).unwrap_or(0),
            test_verdict: Verdict::Pass,
            test_output_tail: last_test_tail.clone(),
            attempts: attempts_used,
            usage: usage.clone(),
        };
        let body = evidence.render_markdown();
        let gh = Command::new("gh")
            .args(["pr", "create", "--title", &format!("ghost: {}", spec_summary), "--body", &body])
            .current_dir(&worktree_path)
            .output()
            .await;
        if let Ok(o) = gh {
            if o.status.success() {
                let stdout = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if stdout.starts_with("http") {
                    pr_url = Some(stdout);
                }
            } else {
                info!(job = %job_id, "gh pr create failed (non-fatal): {}", String::from_utf8_lossy(&o.stderr));
            }
        }
    } else {
        info!(job = %job_id, "push failed or no remote — keeping local branch {}", branch);
    }

    run_log.append(&RunEvent::RunFinished {
        verdict: Verdict::Pass,
        pr_url: pr_url.clone(),
    })?;

    Ok(SliceRunOutcome {
        verdict: Verdict::Pass,
        pr_url,
        run_log_path: run_log.path().to_path_buf(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// A NO-OP worker that writes GHOST_RESULT.md into the workspace.
    struct NoopSliceWorker;

    #[async_trait]
    impl SliceWorker for NoopSliceWorker {
        async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
            tokio::fs::write(req.workspace.join("GHOST_RESULT.md"), &req.prompt)
                .await
                .map_err(Error::Io)?;
            Ok(WorkerResult {
                exit_code: 0,
                final_message: Some("noop complete".into()),
                event_log: std::env::temp_dir().join(format!("ghost-test-{}.ndjson", req.task_id)),
                usage: Default::default(),
            })
        }
    }

    /// A worker that produces nothing (empty diff → escalation path).
    struct EmptySliceWorker;

    #[async_trait]
    impl SliceWorker for EmptySliceWorker {
        async fn execute(&self, _req: WorkerRequest) -> Result<WorkerResult> {
            Ok(WorkerResult {
                exit_code: 0,
                final_message: Some("did nothing".into()),
                event_log: std::env::temp_dir().join("ghost-test-empty.ndjson"),
                usage: Default::default(),
            })
        }
    }

    fn init_temp_repo(dir: &Path) {
        let out = std::process::Command::new("git")
            .args(["init"])
            .current_dir(dir)
            .output()
            .expect("git init");
        assert!(out.status.success());
        for (k, v) in [
            ("user.name", "test"),
            ("user.email", "test@test.local"),
            ("commit.gpgsign", "false"),
        ] {
            let _ = std::process::Command::new("git")
                .args(["config", k, v])
                .current_dir(dir)
                .output();
        }
        std::fs::write(dir.join("README.md"), "# test repo\n").unwrap();
        let out = std::process::Command::new("git")
            .args(["add", "-A"])
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success());
        let out = std::process::Command::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success());
    }

    fn write_spec(dir: &Path) -> PathBuf {
        let spec = "# Spec: hello function\n\n## Goal\nAdd a hello function\n\n## Acceptance Criteria\n- [ ] GHOST_RESULT.md exists\n\n## Out of Scope\n- nothing\n";
        let p = dir.join("spec.md");
        std::fs::write(&p, spec).unwrap();
        p
    }

    #[tokio::test]
    async fn engine_rejects_vague_spec_without_creating_log_or_worktree() {
        let repo_dir = tempfile::tempdir().unwrap();
        let spec_path = repo_dir.path().join("vague.md");
        std::fs::write(&spec_path, "# Spec: Dashboard\n## Goal\nImprove dashboard\n## Acceptance Criteria\n- [ ] Make it better\n").unwrap();
        let runs_dir = repo_dir.path().join("runs");
        let cfg = SliceRunnerConfig {
            repo: repo_dir.path().to_path_buf(),
            spec_path,
            test_command: "true".into(),
            runtime: RuntimeId::Custom("noop".into()),
            branch_prefix: "ghost/".into(),
            runs_dir: runs_dir.clone(),
        };
        let error = run(cfg, Arc::new(NoopSliceWorker)).await.err().expect("vague spec must fail");
        assert!(error.to_string().contains("UNCHECKABLE_CRITERION"));
        assert!(!runs_dir.exists());
    }

    #[tokio::test]
    async fn e2e_pass_with_noop_worker() {
        let repo_dir = tempfile::tempdir().unwrap();
        init_temp_repo(repo_dir.path());
        let spec = write_spec(repo_dir.path());

        let runs_dir = tempfile::tempdir().unwrap();
        let cfg = SliceRunnerConfig {
            repo: repo_dir.path().to_path_buf(),
            spec_path: spec,
            test_command: "[ -f GHOST_RESULT.md ]".to_string(),
            runtime: RuntimeId::Custom("noop".into()),
            branch_prefix: "ghost/".into(),
            runs_dir: runs_dir.path().to_path_buf(),
        };

        let outcome = run(cfg, Arc::new(NoopSliceWorker)).await.unwrap();
        assert_eq!(outcome.verdict, Verdict::Pass);

        // Replay: full event sequence present
        let log = RunLog::new(runs_dir.path(), &parse_job_id(&outcome)).unwrap();
        let _ = log;
        // (job id recovery: just replay via path)
        let events = replay_path(&outcome.run_log_path).unwrap();
        assert!(events.iter().any(|e| matches!(e, RunEvent::RunCreated { .. })));
        assert!(events.iter().any(|e| matches!(e, RunEvent::WorktreeCreated { .. })));
        assert!(events.iter().any(|e| matches!(e, RunEvent::WorkerSpawned { .. })));
        assert!(events.iter().any(|e| matches!(e, RunEvent::DiffCaptured { .. })));
        assert!(events
            .iter()
            .any(|e| matches!(e, RunEvent::TestsFinished { verdict: Verdict::Pass, .. })));
        assert!(events
            .iter()
            .any(|e| matches!(e, RunEvent::RunFinished { verdict: Verdict::Pass, .. })));
    }

    #[tokio::test]
    async fn e2e_escalates_when_no_changes() {
        let repo_dir = tempfile::tempdir().unwrap();
        init_temp_repo(repo_dir.path());
        let spec = write_spec(repo_dir.path());

        let runs_dir = tempfile::tempdir().unwrap();
        let cfg = SliceRunnerConfig {
            repo: repo_dir.path().to_path_buf(),
            spec_path: spec,
            test_command: "[ -f GHOST_RESULT.md ]".to_string(),
            runtime: RuntimeId::Custom("noop".into()),
            branch_prefix: "ghost/".into(),
            runs_dir: runs_dir.path().to_path_buf(),
        };

        let outcome = run(cfg, Arc::new(EmptySliceWorker)).await.unwrap();
        assert_eq!(outcome.verdict, Verdict::Escalated);
        let events = replay_path(&outcome.run_log_path).unwrap();
        assert!(events.iter().any(|e| matches!(e, RunEvent::Escalated { .. })));
    }

    fn parse_job_id(_outcome: &SliceRunOutcome) -> JobId {
        JobId::new()
    }

    fn replay_path(p: &Path) -> std::io::Result<Vec<RunEvent>> {
        let content = std::fs::read_to_string(p)?;
        content
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).map_err(|e| {
                std::io::Error::new(std::io::ErrorKind::InvalidData, e)
            }))
            .collect()
    }
}
