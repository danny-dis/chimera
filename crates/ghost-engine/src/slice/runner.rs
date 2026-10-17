// runner.rs — THE vertical slice loop:
// spec → worktree → worker → factory-captured diff → tests → bounded repair → local evidence
// The factory NEVER trusts agent prose; the diff is captured by the factory.

use crate::slice::diff;
use crate::slice::evidence::EvidenceBundle;
use crate::slice::specparse;
use crate::slice::testrunner::{self, TestOutcome};
use async_trait::async_trait;
use ghost_core::error::{Error, Result};
use ghost_core::ids::{JobId, TaskId};
use ghost_core::runlog::{RunEvent, RunLog, Verdict};
use ghost_core::spec::NLSpec;
use ghost_core::worker::{NodeBudgets, PermissionSet, RuntimeId, WorkerRequest, WorkerResult};
use std::path::PathBuf;
use std::sync::Arc;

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
fn build_prompt(
    spec: &NLSpec,
    workspace: &std::path::Path,
    repair_context: Option<&str>,
) -> String {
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
        p.push_str(&format!(
            "\nPrevious attempt failed tests. Output:\n{}\nFix the failures.",
            ctx
        ));
    }
    p
}

async fn run_git(
    cwd: &std::path::Path,
    args: &[&str],
    envs: &[(&str, &str)],
) -> Result<std::process::Output> {
    crate::slice::shell::git_env(cwd, args, envs).await
}

/// The trusted-local slice loop. Never pushes or creates a pull request.
pub async fn run(cfg: SliceRunnerConfig, worker: Arc<dyn SliceWorker>) -> Result<SliceRunOutcome> {
    run_controlled(cfg, worker, None, None).await
}

pub type RunCancellation = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>;

pub async fn run_controlled(
    cfg: SliceRunnerConfig,
    worker: Arc<dyn SliceWorker>,
    job_id: Option<JobId>,
    cancel: Option<RunCancellation>,
) -> Result<SliceRunOutcome> {
    run_with_policy(cfg, worker, job_id, cancel, None).await
}

pub(crate) async fn run_with_policy(
    mut cfg: SliceRunnerConfig,
    worker: Arc<dyn SliceWorker>,
    job_id: Option<JobId>,
    cancel: Option<RunCancellation>,
    repair: Option<crate::slice::repair::ScopedRepair<'_>>,
) -> Result<SliceRunOutcome> {
    if let Some(policy) = repair {
        policy.policy.validate()?;
    }
    let spec = specparse::parse(&cfg.spec_path)?;
    let report = crate::slice::intake::validate(&spec);
    if report.blocked() {
        return Err(Error::Validation(report.summary()));
    }
    if cfg.test_command.trim().is_empty() {
        return Err(Error::Configuration(
            "A nonblank verification command is required".into(),
        ));
    }
    let native_repo = cfg.repo.canonicalize()?;
    let repo_text = native_repo.to_string_lossy();
    cfg.repo = PathBuf::from(repo_text.strip_prefix(r"\\?\").unwrap_or(&repo_text));
    let prefix = checked_git(&cfg.repo, &["rev-parse", "--show-prefix"], &[]).await?;
    if !prefix.trim().is_empty() {
        return Err(Error::Configuration(
            "--repo must name the Git repository root".into(),
        ));
    }
    let base_head = checked_git(&cfg.repo, &["rev-parse", "--verify", "HEAD"], &[]).await?;
    let acceptance =
        crate::slice::acceptance::AcceptanceGate::freeze(&cfg.spec_path, &spec, &base_head)?;
    let job_id = job_id.unwrap_or_default();
    let run_log = RunLog::create_new(&cfg.runs_dir, &job_id)?;
    let spec_summary = spec.description.chars().take(120).collect::<String>();
    run_log.append(&RunEvent::RunCreated {
        job_id,
        spec_summary: spec_summary.clone(),
    })?;
    if let Err(error) = acceptance.persist_contract(run_log.path()) {
        let _ = run_log.append(&RunEvent::Escalated {
            reason: error.to_string(),
        });
        let _ = run_log.append(&RunEvent::RunFinished {
            verdict: Verdict::Fail,
            pr_url: None,
        });
        return Err(error);
    }
    let mut evidence = EvidenceBundle {
        spec_title: spec_summary.clone(),
        acceptance_criteria: spec.acceptance_criteria.clone(),
        diff_files_changed: 0,
        test_verdict: Verdict::Fail,
        test_output_tail: String::new(),
        attempts: 0,
        usage: Default::default(),
    };
    let mut cancellation = cancel.unwrap_or_else(|| Box::pin(std::future::pending()));
    let mut last_assessment = None;
    let mut last_assessment_attempt = 0;
    let result = tokio::select! {
        biased;
        _ = &mut cancellation => Err(Error::Execution("run cancelled by controller".into())),
        result = run_candidate(&cfg, worker, CandidateInputs { spec: &spec, base_head: &base_head, job_id, run_log: &run_log, acceptance: &acceptance, repair }, &mut evidence, &mut last_assessment, &mut last_assessment_attempt) => result,
    };
    if let Err(error) = &result {
        let mut publication_errors = Vec::new();
        let snapshot = crate::slice::terminal_snapshot::capture(run_log.path(), &base_head).await;
        let terminal_summary = match snapshot {
            Ok(count) => {
                evidence.diff_files_changed = count;
                format!("\n## Terminal candidate\n\nCaptured final retained worktree: {count} files changed.\n")
            }
            Err(capture_error) => {
                if let Err(error) = crate::slice::terminal_snapshot::failed(
                    run_log.path(),
                    &base_head,
                    &capture_error.to_string(),
                ) {
                    publication_errors.push(format!(
                        "evidence quarantine/status publication failed: {error}"
                    ));
                }
                format!("\n## Terminal candidate\n\ncapture_failed: {capture_error}\nFiles changed: unknown\n")
            }
        };
        evidence.test_verdict = Verdict::Fail;
        evidence
            .test_output_tail
            .push_str(&format!("\nTerminal error: {}", error));
        if let Err(report_error) = acceptance.write_final_report(
            run_log.path(),
            last_assessment_attempt,
            last_assessment.as_ref(),
            false,
            format!("terminal failure: {error}"),
        ) {
            publication_errors.push(format!(
                "acceptance failure publication failed: {report_error}"
            ));
        }
        if let Err(error) = std::fs::write(
            run_log.path().with_extension("evidence.md"),
            format!("{}{}", evidence.render_markdown(), terminal_summary),
        ) {
            publication_errors.push(format!("evidence publication failed: {error}"));
        }
        for event in [
            RunEvent::Escalated {
                reason: error.to_string(),
            },
            RunEvent::RunFinished {
                verdict: Verdict::Fail,
                pr_url: None,
            },
        ] {
            if let Err(error) = run_log.append(&event) {
                publication_errors.push(format!("run-log publication failed: {error}"));
            }
        }
        let publication = if publication_errors.is_empty() {
            String::new()
        } else {
            format!("; {}", publication_errors.join("; "))
        };
        return Err(Error::Execution(format!(
            "{}{publication}; Run log: {}; Evidence: {}",
            error,
            run_log.path().display(),
            run_log.path().with_extension("evidence.md").display()
        )));
    }
    result
}

async fn checked_git(
    cwd: &std::path::Path,
    args: &[&str],
    envs: &[(&str, &str)],
) -> Result<String> {
    let out = run_git(cwd, args, envs).await?;
    if !out.status.success() {
        return Err(Error::Repository(format!(
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Immutable identity and policy inputs shared by all candidate attempts.
struct CandidateInputs<'a> {
    spec: &'a NLSpec,
    base_head: &'a str,
    job_id: JobId,
    run_log: &'a RunLog,
    acceptance: &'a crate::slice::acceptance::AcceptanceGate,
    repair: Option<crate::slice::repair::ScopedRepair<'a>>,
}

async fn run_candidate(
    cfg: &SliceRunnerConfig,
    worker: Arc<dyn SliceWorker>,
    inputs: CandidateInputs<'_>,
    evidence: &mut EvidenceBundle,
    last_assessment: &mut Option<crate::slice::acceptance::CheckAssessment>,
    last_assessment_attempt: &mut u32,
) -> Result<SliceRunOutcome> {
    let CandidateInputs {
        spec,
        base_head,
        job_id,
        run_log,
        acceptance,
        repair,
    } = inputs;
    let branch = format!("{}{}", cfg.branch_prefix, job_id);
    let worktree_path = cfg
        .repo
        .parent()
        .unwrap_or(&cfg.repo)
        .join(format!("ghost-run-{}", job_id));
    let wt = worktree_path.to_string_lossy().to_string();
    checked_git(
        &cfg.repo,
        &["worktree", "add", &wt, "-b", &branch, base_head],
        &[],
    )
    .await?;
    run_log.append(&RunEvent::WorktreeCreated {
        path: wt.clone(),
        base_branch: base_head.into(),
    })?;
    // Retain both successful and failed work. No force-removal guard may discard a candidate.
    let mut budgets = NodeBudgets::default();
    if let Some(policy) = repair {
        budgets.max_retries = policy.policy.max_repairs;
        policy.persist(run_log.path())?;
    }
    let max_attempts = 1 + budgets.max_retries;
    let mut last_test_tail = String::new();
    let mut verified_tree = None;
    let mut passed = false;
    let mut previous_worker_tree = None;
    for attempt in 1..=max_attempts {
        evidence.attempts = attempt;
        let task_id = TaskId::new();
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
        let req = WorkerRequest {
            task_id,
            job_id,
            workspace: worktree_path.clone(),
            prompt: {
                let prompt = build_prompt(spec, &worktree_path, repair_ctx);
                if let Some(policy) = repair {
                    policy.prompt(prompt)
                } else {
                    prompt
                }
            },
            runtime: cfg.runtime.clone(),
            model: None,
            permissions: PermissionSet::default(),
            budgets: budgets.clone(),
            env: std::collections::HashMap::new(),
        };
        // Spawn/configuration/timeout/cancellation errors stop immediately, rather than
        // repeatedly retrying an unavailable executable or a cancelled operation.
        let result = worker.execute(req).await?;
        acceptance.ensure_unchanged()?;
        run_log.append(&RunEvent::WorkerFinished {
            attempt,
            exit_code: result.exit_code,
        })?;
        if result.event_log.is_file() {
            std::fs::copy(
                &result.event_log,
                cfg.runs_dir
                    .join(format!("{}-worker-{}.ndjson", job_id, attempt)),
            )?;
        }
        if let Some(cost) = result.usage.cost_usd {
            evidence.usage.cost_usd = Some(evidence.usage.cost_usd.unwrap_or(0.0) + cost);
        }
        if let Some(tokens) = result.usage.input_tokens {
            evidence.usage.input_tokens = Some(evidence.usage.input_tokens.unwrap_or(0) + tokens);
        }
        if let Some(tokens) = result.usage.output_tokens {
            evidence.usage.output_tokens = Some(evidence.usage.output_tokens.unwrap_or(0) + tokens);
        }
        if checked_git(&worktree_path, &["rev-parse", "HEAD"], &[]).await? != base_head {
            return Err(Error::Repository(
                "Worker changed HEAD; candidate must remain uncommitted until factory verification"
                    .into(),
            ));
        }
        let candidate = diff::capture(&worktree_path).await?;
        run_log.append(&RunEvent::DiffCaptured {
            bytes: candidate.patch.len(),
            files_changed: candidate.files_changed,
        })?;
        std::fs::write(run_log.path().with_extension("patch"), &candidate.patch)?;
        evidence.diff_files_changed = candidate.files_changed;
        if let Some(policy) = repair {
            policy
                .archive(&worktree_path, run_log.path(), attempt, "worker")
                .await?;
            if let Some(reason) = policy.scope_violation(&worktree_path).await? {
                last_test_tail = reason;
                break;
            }
        }
        let mut no_changes = candidate.patch.is_empty();
        if repair.is_some() {
            let tree = checked_git(&worktree_path, &["write-tree"], &[]).await?;
            no_changes |= previous_worker_tree.as_ref() == Some(&tree);
            previous_worker_tree = Some(tree);
        }
        evidence.diff_files_changed = candidate.files_changed;
        if result.exit_code != 0 {
            last_test_tail = format!("worker exited with code {}", result.exit_code);
            if repair.is_some() {
                break;
            }
        } else if no_changes {
            last_test_tail = "no changes produced".into();
            if repair.is_some() {
                break;
            }
        } else {
            run_log.append(&RunEvent::TestsStarted {
                command: cfg.test_command.clone(),
            })?;
            let candidate_tree = checked_git(&worktree_path, &["write-tree"], &[]).await?;
            let assessment = acceptance
                .assess_with_completion(
                    &worktree_path,
                    &candidate_tree,
                    run_log.path(),
                    attempt,
                    repair.is_some(),
                )
                .await?;
            *last_assessment = Some(assessment);
            *last_assessment_attempt = attempt;
            let assessment = last_assessment
                .as_ref()
                .expect("assessment was stored before it was read");
            if repair.is_some() {
                if let Err(error) = assessment.ensure_completed() {
                    acceptance.write_report(
                        run_log.path(),
                        attempt,
                        assessment,
                        false,
                        error.to_string(),
                    )?;
                    return Err(error);
                }
            }
            let criteria_passed =
                acceptance.all_criteria_pass(&assessment.evidence, &candidate_tree);
            let before_global_diff = diff::capture(&worktree_path).await?;
            evidence.diff_files_changed = before_global_diff.files_changed;
            let before_global = checked_git(&worktree_path, &["write-tree"], &[]).await?;
            if before_global != candidate_tree {
                last_test_tail =
                    "criterion verification modified the candidate before global regression".into();
                acceptance.write_report(
                    run_log.path(),
                    attempt,
                    assessment,
                    false,
                    &last_test_tail,
                )?;
                evidence.test_output_tail = last_test_tail.clone();
                if let Some(policy) = repair {
                    policy
                        .archive(&worktree_path, run_log.path(), attempt, "verification")
                        .await?;
                    break;
                }
                continue;
            }
            let (outcome, completed): (TestOutcome, bool) =
                testrunner::run_tests_observed(&worktree_path, &cfg.test_command).await?;
            run_log.append(&RunEvent::TestsFinished {
                verdict: outcome.verdict,
                output_tail: outcome.output_tail.clone(),
            })?;
            last_test_tail = outcome.output_tail;
            if repair.is_some() {
                std::fs::write(
                    run_log
                        .path()
                        .with_extension(format!("attempt-{attempt}.regression.txt")),
                    &last_test_tail,
                )?;
            }
            evidence.test_output_tail = last_test_tail.clone();
            if repair.is_some() && !completed {
                let reason = "regression checker terminated abnormally; inspection required";
                acceptance.write_report(run_log.path(), attempt, assessment, false, reason)?;
                return Err(Error::Execution(reason.into()));
            }
            // Capture the retained state even after a failing verifier. Compare exact
            // Git trees, including binary contents and modes, before accepting a pass.
            let after_tests = diff::capture(&worktree_path).await?;
            let after_tree = checked_git(&worktree_path, &["write-tree"], &[]).await?;
            evidence.diff_files_changed = after_tests.files_changed;
            std::fs::write(run_log.path().with_extension("patch"), &after_tests.patch)?;
            if let Some(policy) = repair {
                policy
                    .archive(&worktree_path, run_log.path(), attempt, "verification")
                    .await?;
                if checked_git(&worktree_path, &["rev-parse", "HEAD"], &[]).await? != base_head {
                    return Err(Error::Repository("Verification changed HEAD".into()));
                }
            }
            acceptance.ensure_unchanged()?;
            let tree_stable = after_tree == candidate_tree;
            let outputs_exist = acceptance.output_refs_exist(assessment);
            let accepted =
                outcome.verdict == Verdict::Pass && criteria_passed && tree_stable && outputs_exist;
            let acceptance_reason = if !criteria_passed {
                "one or more declared criterion checks failed"
            } else if outcome.verdict != Verdict::Pass {
                "global regression command failed"
            } else if !tree_stable {
                "verification modified the candidate"
            } else if !outputs_exist {
                "criterion output references disappeared before finalization"
            } else {
                "all declared criterion checks and the global regression command passed"
            };
            acceptance.write_report(
                run_log.path(),
                attempt,
                assessment,
                accepted,
                acceptance_reason,
            )?;
            if accepted {
                if repair.is_some() {
                    crate::slice::repair::validate_attempts(
                        run_log.path(),
                        attempt,
                        &candidate_tree,
                    )?;
                }
                verified_tree = Some(candidate_tree);
                passed = true;
                evidence.test_output_tail = last_test_tail.clone();
                break;
            }
            if repair.is_some() && (!tree_stable || !outputs_exist) {
                last_test_tail.push_str(&format!("\n{acceptance_reason}; repair stopped"));
                break;
            }
            if repair.is_some() {
                crate::slice::repair::validate_failed_attempts(
                    run_log.path(),
                    attempt,
                    &candidate_tree,
                )?;
            }
            if !criteria_passed {
                last_test_tail.push_str(
                    "\nDeclared criterion checks did not all pass; see acceptance checklist.",
                );
                last_test_tail.push('\n');
                last_test_tail.push_str(&acceptance.repair_feedback(assessment, run_log.path()));
            } else if outcome.verdict == Verdict::Pass {
                last_test_tail
                    .push_str("\nVerification modified the candidate; it must be verified again.");
            }
        }
        evidence.test_output_tail = last_test_tail.clone();
        if attempt < max_attempts {
            run_log.append(&RunEvent::RepairScheduled {
                attempt,
                reason: last_test_tail.clone(),
            })?;
        }
    }
    let verdict = if passed {
        Verdict::Pass
    } else {
        Verdict::Escalated
    };
    evidence.test_verdict = verdict;
    evidence.test_output_tail = last_test_tail;
    if !passed {
        std::fs::write(
            run_log.path().with_extension("evidence.md"),
            evidence.render_markdown(),
        )?;
        run_log.append(&RunEvent::Escalated {
            reason: "Worker/change/verification checks did not pass within the attempt budget"
                .into(),
        })?;
    } else {
        if checked_git(&worktree_path, &["rev-parse", "HEAD"], &[]).await? != base_head {
            return Err(Error::Repository("Verification changed HEAD".into()));
        }
        let git_env = [
            ("GIT_AUTHOR_NAME", "ghost-factory"),
            ("GIT_AUTHOR_EMAIL", "ghost@factory.local"),
            ("GIT_COMMITTER_NAME", "ghost-factory"),
            ("GIT_COMMITTER_EMAIL", "ghost@factory.local"),
        ];
        let commit_msg = format!("ghost: {} (job {})", evidence.spec_title, job_id);
        checked_git(&worktree_path, &["commit", "-m", &commit_msg], &git_env).await?;
        // Hooks execute after verification and can touch inputs outside the worktree.
        acceptance.ensure_unchanged()?;
        let commit = checked_git(&worktree_path, &["rev-parse", "HEAD"], &[]).await?;
        let committed_tree =
            checked_git(&worktree_path, &["rev-parse", "HEAD^{tree}"], &[]).await?;
        if commit == base_head || Some(committed_tree) != verified_tree {
            return Err(Error::Repository(
                "Committed changes differ from the verified candidate (check Git hooks)".into(),
            ));
        }
        if !checked_git(&worktree_path, &["status", "--porcelain"], &[])
            .await?
            .is_empty()
        {
            return Err(Error::Repository(
                "Commit hooks left unverified working-tree/index changes".into(),
            ));
        }
        let assessment = last_assessment.as_ref().ok_or_else(|| {
            Error::Execution("accepted candidate has no factory criterion assessment".into())
        })?;
        if !acceptance.output_refs_exist(assessment) {
            return Err(Error::Execution(
                "criterion output references disappeared before finalization".into(),
            ));
        }
        let markdown = format!("{}\n{}\n## Local candidate\n\n- Branch: `{}`\n- Commit: `{}`\n- Worktree: `{}`\n- Verification command: `{}`\n", evidence.render_markdown(), acceptance.checklist_markdown(assessment, run_log.path()), branch, commit, wt, cfg.test_command);
        std::fs::write(run_log.path().with_extension("evidence.md"), markdown)?;
    }
    run_log.append(&RunEvent::RunFinished {
        verdict,
        pr_url: None,
    })?;
    acceptance.write_final_report(
        run_log.path(),
        *last_assessment_attempt,
        last_assessment.as_ref(),
        passed,
        if passed {
            "candidate committed, hooks left a clean worktree, and the run log finished"
        } else {
            "worker/change/verification checks did not pass within the attempt budget"
        },
    )?;
    Ok(SliceRunOutcome {
        verdict,
        pr_url: None,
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
        std::fs::write(
            format!("{}.checks.json", p.display()),
            r#"{
  "schema_version": 1,
  "policy_id": "runner-fixture",
  "checks": [{
    "criterion_id": "criterion-1",
    "criterion_text": "GHOST_RESULT.md exists",
    "evaluator_id": "shell",
    "command": "[ -f GHOST_RESULT.md ]"
  }]
}"#,
        )
        .unwrap();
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
        let error = run(cfg, Arc::new(NoopSliceWorker))
            .await
            .err()
            .expect("vague spec must fail");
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
        assert!(events
            .iter()
            .any(|e| matches!(e, RunEvent::RunCreated { .. })));
        assert!(events
            .iter()
            .any(|e| matches!(e, RunEvent::WorktreeCreated { .. })));
        assert!(events
            .iter()
            .any(|e| matches!(e, RunEvent::WorkerSpawned { .. })));
        assert!(events
            .iter()
            .any(|e| matches!(e, RunEvent::DiffCaptured { .. })));
        assert!(events.iter().any(|e| matches!(
            e,
            RunEvent::TestsFinished {
                verdict: Verdict::Pass,
                ..
            }
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            RunEvent::RunFinished {
                verdict: Verdict::Pass,
                ..
            }
        )));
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
        assert!(events
            .iter()
            .any(|e| matches!(e, RunEvent::Escalated { .. })));
    }

    fn parse_job_id(_outcome: &SliceRunOutcome) -> JobId {
        JobId::new()
    }

    fn replay_path(p: &Path) -> std::io::Result<Vec<RunEvent>> {
        let content = std::fs::read_to_string(p)?;
        content
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                serde_json::from_str(l)
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
            })
            .collect()
    }
}
