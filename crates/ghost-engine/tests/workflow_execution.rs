use async_trait::async_trait;
use ghost_core::{
    error::Result,
    worker::{RuntimeId, WorkerRequest, WorkerResult},
};
use ghost_engine::slice::runner::SliceWorker;
use ghost_engine::workflow::{execute, Plan, RunOptions};
use std::{
    path::Path,
    process::Command,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().into()
}

struct Writer(AtomicUsize);
#[async_trait]
impl SliceWorker for Writer {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        self.0.fetch_add(1, Ordering::SeqCst);
        let (file, contents) = if req.prompt.contains("Goal: Create first.txt") {
            ("first.txt", "first")
        } else {
            assert!(
                req.workspace.join("first.txt").is_file(),
                "dependency candidate was not integrated"
            );
            ("second.txt", "second")
        };
        std::fs::write(req.workspace.join(file), contents)?;
        Ok(WorkerResult {
            exit_code: 0,
            final_message: None,
            event_log: req.workspace.join("no-events"),
            usage: Default::default(),
        })
    }
}

#[tokio::test]
async fn accepted_dependency_is_carried_into_next_slice_and_restart_skips_workers() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    git(&repo, &["init"]);
    git(&repo, &["config", "user.name", "Fixture"]);
    git(&repo, &["config", "user.email", "fixture@example.invalid"]);
    git(&repo, &["config", "commit.gpgsign", "false"]);
    std::fs::write(repo.join("README.md"), "fixture").unwrap();
    git(&repo, &["add", "README.md"]);
    git(&repo, &["commit", "-m", "baseline"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);
    let mut nodes = Vec::new();
    for (id, deps, file) in [
        ("first", vec![], "first.txt"),
        ("second", vec!["first"], "second.txt"),
    ] {
        let spec = dir.path().join(format!("{id}.md"));
        std::fs::write(&spec, format!("# Spec: Create {file}\n## Goal\nCreate {file}\n## Acceptance Criteria\n- [ ] {file} exists\n")).unwrap();
        std::fs::write(format!("{}.checks.json", spec.display()), serde_json::to_vec(&serde_json::json!({
            "schema_version": 1, "policy_id": "workflow-fixture-v1", "checks": [{"criterion_id":"criterion-1", "criterion_text":format!("{file} exists"), "evaluator_id":"file-v1", "command":format!("test -f {file}")}]
        })).unwrap()).unwrap();
        nodes.push(serde_json::json!({"id":id,"depends_on":deps,"spec":spec,"test_command":format!("test -f {file}"),"owns":[file]}));
    }
    let plan_path = dir.path().join("plan.json");
    std::fs::write(&plan_path, serde_json::to_vec(&serde_json::json!({"schema_version":1,"nodes":nodes,"final_command":"test -f first.txt && test -f second.txt"})).unwrap()).unwrap();
    let plan = Plan::load(&plan_path).unwrap();
    let worker = Arc::new(Writer(AtomicUsize::new(0)));
    let options = RunOptions {
        repo: repo.clone(),
        state_dir: dir.path().join("state"),
        runtime: RuntimeId::Custom("fixture".into()),
    };
    let state = execute(&plan, &options, worker.clone()).await.unwrap();
    assert!(state.accepted);
    assert_eq!(worker.0.load(Ordering::SeqCst), 2);
    assert!(state.current_repo.join("second.txt").is_file());
    assert_eq!(
        git(&repo, &["rev-parse", "HEAD"]),
        base,
        "original branch was changed"
    );
    assert!(
        execute(&plan, &options, worker.clone())
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(
        worker.0.load(Ordering::SeqCst),
        2,
        "restart replayed accepted work"
    );
}
