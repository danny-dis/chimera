use async_trait::async_trait;
use ghost_core::error::{Error, Result};
use ghost_core::ids::JobId;
use ghost_core::runlog::{RunEvent, RunLog, Verdict};
use ghost_core::worker::{RuntimeId, WorkerRequest, WorkerResult};
use ghost_engine::slice::runner::{run_controlled, SliceRunnerConfig, SliceWorker};
use ghost_engine::slice::shell;
use std::path::PathBuf;
use std::sync::Arc;

struct BlocksEvidence(PathBuf);

#[async_trait]
impl SliceWorker for BlocksEvidence {
    async fn execute(&self, request: WorkerRequest) -> Result<WorkerResult> {
        std::fs::write(request.workspace.join("partial.bin"), [0, 255, 17])?;
        std::fs::create_dir(self.0.join(format!("{}.evidence.md", request.job_id)))?;
        Err(Error::Execution("original fixture worker failure".into()))
    }
}

#[tokio::test]
async fn evidence_publication_failure_preserves_original_error_and_terminal_event() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    for args in [
        vec!["init"],
        vec!["config", "user.name", "Ghost regression"],
        vec!["config", "user.email", "probe@localhost"],
        vec!["config", "commit.gpgsign", "false"],
    ] {
        assert!(shell::git(&repo, &args).await.unwrap().status.success());
    }
    std::fs::write(repo.join("README.md"), "fixture\n").unwrap();
    for args in [vec!["add", "README.md"], vec!["commit", "-qm", "fixture"]] {
        assert!(shell::git(&repo, &args).await.unwrap().status.success());
    }
    let spec = root.path().join("spec.md");
    std::fs::write(&spec, "# Spec: greeting\n## Goal\nCreate greeting.txt.\n## Acceptance Criteria\n- [ ] greeting.txt contains hello\n").unwrap();
    std::fs::write(
        format!("{}.checks.json", spec.display()),
        r#"{
  "schema_version": 1,
  "policy_id": "publication-failure-fixture",
  "checks": [{
    "criterion_id": "criterion-1",
    "criterion_text": "greeting.txt contains hello",
    "evaluator_id": "shell",
    "command": "grep -q hello greeting.txt"
  }]
}"#,
    )
    .unwrap();
    let runs = root.path().join("runs");
    let id = JobId::new();
    let outcome = run_controlled(
        SliceRunnerConfig {
            repo,
            spec_path: spec,
            test_command: "exit 0".into(),
            runtime: RuntimeId::Custom("fixture".into()),
            branch_prefix: "ghost/".into(),
            runs_dir: runs.clone(),
        },
        Arc::new(BlocksEvidence(runs.clone())),
        Some(id),
        None,
    )
    .await;
    let error = match outcome {
        Err(error) => error.to_string(),
        Ok(_) => panic!("failed worker reported success"),
    };
    assert!(
        error.contains("original fixture worker failure"),
        "original failure was lost: {error}"
    );
    assert!(
        error.contains("evidence publication failed"),
        "publication failure was hidden: {error}"
    );
    let events = RunLog::new(runs, &id).unwrap().replay().unwrap();
    assert!(events.iter().any(|event| matches!(
        event,
        RunEvent::RunFinished {
            verdict: Verdict::Fail,
            ..
        }
    )));
}
