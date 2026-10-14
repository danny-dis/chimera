use async_trait::async_trait;
use ghost_core::error::{Error, Result};
use ghost_core::worker::{RuntimeId, WorkerRequest, WorkerResult};
use ghost_engine::slice::runner::{run, SliceRunnerConfig, SliceWorker};
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

fn git(repo: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

struct Fixture {
    root: tempfile::TempDir,
    repo: PathBuf,
    runs: PathBuf,
    base: String,
}
impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        git(&repo, &["init"]);
        for (key, value) in [
            ("user.name", "test"),
            ("user.email", "test@local"),
            ("commit.gpgsign", "false"),
            ("core.autocrlf", "false"),
        ] {
            git(&repo, &["config", key, value]);
        }
        std::fs::write(repo.join("README.md"), "base\n").unwrap();
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-qm", "base"]);
        let base = git(&repo, &["rev-parse", "HEAD"]);
        let runs = root.path().join("runs");
        std::fs::write(root.path().join("spec.md"), "# Spec: retained candidate\n\n## Goal\nWrite candidate files\n\n## Acceptance Criteria\n- [ ] added.txt exists\n\n## Out of Scope\n- publishing\n").unwrap();
        std::fs::write(
            root.path().join("spec.md.checks.json"),
            r#"{
  "schema_version": 1,
  "policy_id": "failure-evidence-fixture",
  "checks": [{
    "criterion_id": "criterion-1",
    "criterion_text": "added.txt exists",
    "evaluator_id": "shell",
    "command": "[ -f added.txt ]"
  }]
}"#,
        )
        .unwrap();
        Self {
            root,
            repo,
            runs,
            base,
        }
    }
    fn cfg(&self, command: &str) -> SliceRunnerConfig {
        SliceRunnerConfig {
            repo: self.repo.clone(),
            spec_path: self.root.path().join("spec.md"),
            test_command: command.into(),
            runtime: RuntimeId::Custom("test".into()),
            branch_prefix: "ghost/".into(),
            runs_dir: self.runs.clone(),
        }
    }
    fn log(&self) -> PathBuf {
        std::fs::read_dir(&self.runs)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.extension().is_some_and(|e| e == "jsonl"))
            .expect("run log")
    }
    fn candidate(&self) -> PathBuf {
        std::fs::read_dir(self.root.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("ghost-run-")
            })
            .unwrap()
    }
}

#[derive(Clone, Copy)]
enum Failure {
    Worker,
    Timeout,
    Spawn,
    Stage,
    Hook,
    Recapture,
    Repair,
}
struct MutatingWorker {
    failure: Failure,
    calls: AtomicUsize,
}
#[async_trait]
impl SliceWorker for MutatingWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        let attempt = self.calls.fetch_add(1, Ordering::SeqCst);
        let bash = if cfg!(windows) {
            "C:/Program Files/Git/bin/bash.exe"
        } else {
            "bash"
        };
        // Real child process mutates tracked, untracked text and binary files before failing.
        let out = tokio::process::Command::new(bash).current_dir(&req.workspace)
            .args(["-c", "printf 'partial-final\n' > README.md; printf 'retained\n' > added.txt; printf '\\000\\001\\002' > new.bin; exit 7"])
            .output().await.unwrap();
        assert_eq!(out.status.code(), Some(7));
        if matches!(self.failure, Failure::Recapture | Failure::Repair) && attempt == 0 {
            std::fs::write(req.workspace.join("README.md"), "previous-attempt\n").unwrap();
        } else {
            match self.failure {
                Failure::Worker | Failure::Repair => {
                    return Err(Error::Execution(
                        "worker exited 7 after partial work".into(),
                    ))
                }
                Failure::Timeout => {
                    let mut command = tokio::process::Command::new(bash);
                    command
                        .current_dir(&req.workspace)
                        .args(["-c", "exec sleep 2"])
                        .kill_on_drop(true);
                    assert!(tokio::time::timeout(
                        std::time::Duration::from_millis(100),
                        command.status()
                    )
                    .await
                    .is_err());
                    return Err(Error::Execution("worker timeout after partial work".into()));
                }
                Failure::Spawn => {
                    let err = tokio::process::Command::new("ghost-test-nonexistent-worker-238947")
                        .status()
                        .await
                        .unwrap_err();
                    return Err(Error::Execution(format!("worker spawn failed: {err}")));
                }
                Failure::Stage => {
                    let lock = git(
                        &req.workspace,
                        &[
                            "rev-parse",
                            "--path-format=absolute",
                            "--git-path",
                            "index.lock",
                        ],
                    );
                    std::fs::write(lock, "held by test\n").unwrap();
                }
                Failure::Hook => {
                    let hooks = req.workspace.join("test-hooks");
                    std::fs::create_dir(&hooks).unwrap();
                    let hook = hooks.join("pre-commit");
                    std::fs::write(&hook, "#!/bin/sh\nprintf 'hook-final\\n' > README.md\nprintf 'hook-untracked\\n' > hook.txt\nprintf '\\000\\377' > hook.bin\nexit 1\n").unwrap();
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755))
                            .unwrap();
                    }
                    git(
                        &req.workspace,
                        &["config", "core.hooksPath", hooks.to_str().unwrap()],
                    );
                }
                Failure::Recapture => {
                    std::fs::write(
                        req.workspace.join(".gitattributes"),
                        "README.md filter=broken\n",
                    )
                    .unwrap();
                    git(&req.workspace, &["config", "filter.broken.clean", "false"]);
                    git(
                        &req.workspace,
                        &["config", "filter.broken.required", "true"],
                    );
                    return Err(Error::Execution(
                        "original worker failure before recapture".into(),
                    ));
                }
            }
        }
        Ok(WorkerResult {
            exit_code: 0,
            final_message: None,
            event_log: req.workspace.join("missing-events.ndjson"),
            usage: Default::default(),
        })
    }
}

async fn assert_final_patch(failure: Failure, expected_error: &str, command: &str) {
    let fixture = Fixture::new();
    let error = run(
        fixture.cfg(command),
        Arc::new(MutatingWorker {
            failure,
            calls: AtomicUsize::new(0),
        }),
    )
    .await
    .err()
    .expect("terminal failure")
    .to_string();
    assert!(error.contains(expected_error), "{error}");
    let log = fixture.log();
    let patch = std::fs::read_to_string(log.with_extension("patch")).expect("terminal patch");
    let candidate = fixture.candidate();
    let final_text = std::fs::read_to_string(candidate.join("README.md")).unwrap();
    assert!(
        patch.contains(&format!("+{}", final_text.trim())),
        "patch must reflect final retained text: {patch}"
    );
    assert!(patch.contains("added.txt"));
    assert!(
        patch.contains("GIT binary patch"),
        "binary content must be recoverable"
    );
    if matches!(failure, Failure::Hook) {
        assert!(patch.contains("hook.txt"));
        assert!(patch.contains("hook.bin"));
    }
    let snapshot: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(log.with_extension("terminal.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(snapshot["status"], "captured");
    assert_eq!(snapshot["base_head"], fixture.base);
    let evidence = std::fs::read_to_string(log.with_extension("evidence.md")).unwrap();
    assert!(evidence.contains("Terminal candidate"));
    assert!(evidence.contains("FAIL"));
    assert!(!evidence.contains("**PASS**"));
    // Reapply the terminal patch to the original base, proving all retained file bytes.
    let replay = fixture.root.path().join("replay");
    git(
        &fixture.repo,
        &[
            "worktree",
            "add",
            "--detach",
            replay.to_str().unwrap(),
            &fixture.base,
        ],
    );
    git(
        &replay,
        &[
            "apply",
            "--binary",
            log.with_extension("patch").to_str().unwrap(),
        ],
    );
    for name in ["README.md", "added.txt", "new.bin"] {
        assert_eq!(
            std::fs::read(replay.join(name)).unwrap(),
            std::fs::read(candidate.join(name)).unwrap()
        );
    }
    if matches!(failure, Failure::Hook) {
        for name in ["hook.txt", "hook.bin"] {
            assert_eq!(
                std::fs::read(replay.join(name)).unwrap(),
                std::fs::read(candidate.join(name)).unwrap()
            );
        }
    }
    assert_eq!(git(&fixture.repo, &["rev-parse", "HEAD"]), fixture.base);
}

#[tokio::test]
async fn worker_error_retains_final_partial_patch() {
    assert_final_patch(Failure::Worker, "worker exited 7", "true").await;
}
#[tokio::test]
async fn worker_timeout_retains_final_partial_patch() {
    assert_final_patch(Failure::Timeout, "worker timeout", "true").await;
}
#[tokio::test]
async fn worker_spawn_error_retains_final_partial_patch() {
    assert_final_patch(Failure::Spawn, "worker spawn failed", "true").await;
}
#[tokio::test]
async fn staging_failure_captures_without_reusing_or_mutating_locked_index() {
    assert_final_patch(Failure::Stage, "git add failed", "true").await;
}
#[tokio::test]
async fn failed_commit_hook_captures_post_hook_worktree() {
    assert_final_patch(Failure::Hook, "failed", "true").await;
}
#[tokio::test]
async fn repair_error_replaces_previous_attempt_patch() {
    assert_final_patch(Failure::Repair, "worker exited 7", "false").await;
}
#[tokio::test]
async fn recapture_failure_is_explicit_and_preserves_original_error() {
    let fixture = Fixture::new();
    let error = run(
        fixture.cfg("false"),
        Arc::new(MutatingWorker {
            failure: Failure::Recapture,
            calls: AtomicUsize::new(0),
        }),
    )
    .await
    .err()
    .unwrap()
    .to_string();
    assert!(
        error.contains("original worker failure before recapture"),
        "{error}"
    );
    let log = fixture.log();
    let snapshot: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(log.with_extension("terminal.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(snapshot["status"], "capture_failed");
    assert!(snapshot["capture_error"]
        .as_str()
        .unwrap()
        .contains("filter"));
    assert!(
        !log.with_extension("patch").exists(),
        "stale patch must not masquerade as final evidence"
    );
    let evidence = std::fs::read_to_string(log.with_extension("evidence.md")).unwrap();
    assert!(evidence.contains("capture_failed"));
    assert!(evidence.contains("Files changed: unknown"));
    assert!(
        std::fs::read_to_string(fixture.candidate().join("README.md"))
            .unwrap()
            .contains("partial-final")
    );
}
