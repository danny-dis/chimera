use async_trait::async_trait;
use ghost_core::error::Result;
use ghost_core::runlog::Verdict;
use ghost_core::worker::{RuntimeId, WorkerRequest, WorkerResult};
use ghost_engine::slice::runner::{run, SliceRunnerConfig, SliceWorker};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

struct Writer {
    exit_code: i32,
}
#[async_trait]
impl SliceWorker for Writer {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        std::fs::write(req.workspace.join("result.txt"), "hello\n")?;
        Ok(WorkerResult {
            exit_code: self.exit_code,
            final_message: Some("done".into()),
            event_log: req.workspace.join("worker.ndjson"),
            usage: Default::default(),
        })
    }
}

struct Fixture {
    dir: tempfile::TempDir,
    repo: std::path::PathBuf,
    remote: std::path::PathBuf,
    spec: std::path::PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        let remote = dir.path().join("remote.git");
        std::fs::create_dir(&repo).unwrap();
        std::fs::create_dir(&remote).unwrap();
        git(&repo, &["init"]);
        git(&repo, &["config", "user.name", "Fixture"]);
        git(&repo, &["config", "user.email", "fixture@example.invalid"]);
        git(&repo, &["config", "commit.gpgsign", "false"]);
        std::fs::write(repo.join("README.md"), "fixture\n").unwrap();
        git(&repo, &["add", "README.md"]);
        git(&repo, &["commit", "-m", "fixture"]);
        git(&remote, &["init", "--bare"]);
        git(
            &repo,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        let spec = dir.path().join("spec.md");
        std::fs::write(&spec, "# Spec: Write result\n## Goal\nCreate result.txt.\n## Acceptance Criteria\n- [ ] result.txt exists\n## Out of Scope\n- Publishing\n").unwrap();
        std::fs::write(
            format!("{}.checks.json", spec.display()),
            r#"{
  "schema_version": 1,
  "policy_id": "trusted-local-slice-truth-v1",
  "checks": [{
    "criterion_id": "criterion-1",
    "criterion_text": "result.txt exists",
    "evaluator_id": "local-result-file-v1",
    "command": "[ -f result.txt ]"
  }]
}"#,
        )
        .unwrap();
        Self {
            dir,
            repo,
            remote,
            spec,
        }
    }
    fn config(&self, command: &str) -> SliceRunnerConfig {
        SliceRunnerConfig {
            repo: self.repo.clone(),
            spec_path: self.spec.clone(),
            test_command: command.into(),
            runtime: RuntimeId::Custom("writer".into()),
            branch_prefix: "ghost/".into(),
            runs_dir: self.dir.path().join("runs"),
        }
    }
    fn worktree(&self, log: &Path) -> std::path::PathBuf {
        let events = std::fs::read_to_string(log).unwrap();
        events
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
            .find(|v| v["kind"] == "worktree_created")
            .unwrap()["path"]
            .as_str()
            .unwrap()
            .into()
    }
    fn cleanup(&self, path: &Path) {
        git(
            &self.repo,
            &["worktree", "remove", "--force", path.to_str().unwrap()],
        );
    }
}

#[tokio::test]
async fn successful_run_is_local_only_even_with_an_origin() {
    let f = Fixture::new();
    let original_head = git(&f.repo, &["rev-parse", "HEAD"]);
    let outcome = run(
        f.config("[ -f result.txt ]"),
        Arc::new(Writer { exit_code: 0 }),
    )
    .await
    .unwrap();
    assert_eq!(outcome.verdict, Verdict::Pass);
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), original_head);
    assert!(outcome.pr_url.is_none());
    assert!(
        git(&f.remote, &["for-each-ref", "--format=%(refname)"]).is_empty(),
        "local execution pushed to origin without authorization"
    );
    let wt = f.worktree(&outcome.run_log_path);
    assert!(
        wt.join("result.txt").exists(),
        "successful candidate must remain inspectable"
    );
    assert_ne!(git(&wt, &["rev-parse", "HEAD"]), original_head);
    let evidence =
        std::fs::read_to_string(outcome.run_log_path.with_extension("evidence.md")).unwrap();
    assert!(evidence.contains("PASS"));
    assert!(outcome.run_log_path.with_extension("patch").exists());
    f.cleanup(&wt);
}

#[tokio::test]
async fn nonzero_worker_cannot_pass_even_with_changes_and_passing_tests() {
    let f = Fixture::new();
    let outcome = run(
        f.config("printf 'verification invoked'"),
        Arc::new(Writer { exit_code: 7 }),
    )
    .await
    .unwrap();
    assert_eq!(outcome.verdict, Verdict::Escalated);
    let log = std::fs::read_to_string(&outcome.run_log_path).unwrap();
    assert!(!log.contains("\"kind\":\"tests_started\""));
    let wt = f.worktree(&outcome.run_log_path);
    assert!(wt.join("result.txt").exists(), "failed work was deleted");
    f.cleanup(&wt);
}

#[tokio::test]
async fn failing_tests_are_real_bounded_and_preserve_work() {
    let f = Fixture::new();
    let outcome = run(
        f.config("printf 'real failure'; exit 9"),
        Arc::new(Writer { exit_code: 0 }),
    )
    .await
    .unwrap();
    assert_eq!(outcome.verdict, Verdict::Escalated);
    let log = std::fs::read_to_string(&outcome.run_log_path).unwrap();
    assert_eq!(log.matches("\"kind\":\"worker_spawned\"").count(), 3);
    assert!(log.contains("real failure"));
    assert!(log.contains("\"kind\":\"run_finished\""));
    let wt = f.worktree(&outcome.run_log_path);
    assert!(wt.join("result.txt").exists());
    f.cleanup(&wt);
}

#[tokio::test]
async fn blank_verification_rejected_before_state() {
    let f = Fixture::new();
    assert!(run(f.config("  "), Arc::new(Writer { exit_code: 0 }))
        .await
        .is_err());
    assert!(!f.dir.path().join("runs").exists());
}

#[tokio::test]
async fn failed_commit_never_reports_pass_and_records_terminal_failure() {
    let f = Fixture::new();
    git(
        &f.repo,
        &[
            "config",
            "core.hooksPath",
            f.dir.path().join("hooks").to_str().unwrap(),
        ],
    );
    std::fs::create_dir(f.dir.path().join("hooks")).unwrap();
    let hook = f.dir.path().join("hooks/pre-commit");
    std::fs::write(&hook, "#!/bin/sh\nexit 42\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert!(run(
        f.config("[ -f result.txt ]"),
        Arc::new(Writer { exit_code: 0 })
    )
    .await
    .is_err());
    let log = std::fs::read_dir(f.dir.path().join("runs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
        .unwrap();
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(text.contains("\"kind\":\"run_finished\",\"verdict\":\"fail\""));
    let evidence = std::fs::read_to_string(log.with_extension("evidence.md")).unwrap();
    assert!(evidence.contains("FAIL"));
    assert!(evidence.contains("git"));
    f.cleanup(&f.worktree(&log));
}

#[tokio::test]
async fn staging_failure_cannot_reuse_a_stale_candidate() {
    let f = Fixture::new();
    std::fs::write(f.repo.join("result.txt"), "staged\n").unwrap();
    git(&f.repo, &["add", "result.txt"]);
    std::fs::write(f.repo.join(".git/index.lock"), "locked").unwrap();
    assert!(
        ghost_engine::slice::diff::capture(&f.repo).await.is_err(),
        "git add failed but stale staged content was accepted"
    );
}

#[tokio::test]
async fn failed_verification_retains_its_actual_final_patch() {
    let f = Fixture::new();
    let outcome = run(
        f.config("printf 'verifier output\n' >> verifier.txt; exit 9"),
        Arc::new(Writer { exit_code: 0 }),
    )
    .await
    .unwrap();
    assert_eq!(outcome.verdict, Verdict::Escalated);
    let patch = std::fs::read_to_string(outcome.run_log_path.with_extension("patch")).unwrap();
    assert!(
        patch.contains("verifier.txt"),
        "retained patch omits changes from failing verification"
    );
    let wt = f.worktree(&outcome.run_log_path);
    let actual = ghost_engine::slice::diff::capture(&wt).await.unwrap();
    assert_eq!(
        patch, actual.patch,
        "last failing verification is missing from retained patch"
    );
    f.cleanup(&wt);
}

#[tokio::test]
async fn commit_hook_cannot_leave_unverified_dirty_work_and_report_pass() {
    let f = Fixture::new();
    let hooks = f.dir.path().join("hooks");
    std::fs::create_dir(&hooks).unwrap();
    git(
        &f.repo,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    let hook = hooks.join("post-commit");
    std::fs::write(&hook, "#!/bin/sh\nprintf 'unverified' > result.txt\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert!(run(
        f.config("[ -f result.txt ]"),
        Arc::new(Writer { exit_code: 0 })
    )
    .await
    .is_err());
    let log = std::fs::read_dir(f.dir.path().join("runs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
        .unwrap();
    f.cleanup(&f.worktree(&log));
}

struct BinaryWriter;
#[async_trait]
impl SliceWorker for BinaryWriter {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        std::fs::write(req.workspace.join("result.txt"), b"\0one")?;
        Ok(WorkerResult {
            exit_code: 0,
            final_message: None,
            event_log: req.workspace.join("absent"),
            usage: Default::default(),
        })
    }
}

#[tokio::test]
async fn commit_hook_cannot_change_binary_content_and_report_pass() {
    let f = Fixture::new();
    let hooks = f.dir.path().join("hooks");
    std::fs::create_dir(&hooks).unwrap();
    git(
        &f.repo,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    let hook = hooks.join("pre-commit");
    std::fs::write(
        &hook,
        "#!/bin/sh\nprintf '\\000two' > result.txt\ngit add result.txt\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert!(
        run(f.config("[ -f result.txt ]"), Arc::new(BinaryWriter))
            .await
            .is_err(),
        "textual binary-diff summary hid unverified committed content"
    );
    let log = std::fs::read_dir(f.dir.path().join("runs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
        .unwrap();
    f.cleanup(&f.worktree(&log));
}

#[test]
fn aggregate_test_pass_does_not_fabricate_per_criterion_acceptance() {
    let evidence = ghost_engine::slice::evidence::EvidenceBundle {
        spec_title: "Result".into(),
        acceptance_criteria: vec!["result.txt exists".into()],
        diff_files_changed: 1,
        test_verdict: Verdict::Pass,
        test_output_tail: "actual output".into(),
        attempts: 1,
        usage: Default::default(),
    }
    .render_markdown();
    assert!(!evidence.contains("✅ result.txt exists"));
    assert!(evidence.contains("not independently assessed"));
}
