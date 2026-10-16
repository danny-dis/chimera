use async_trait::async_trait;
use ghost_core::{
    error::{Error, Result},
    worker::{RuntimeId, WorkerRequest, WorkerResult},
};
use ghost_engine::{
    slice::runner::SliceWorker,
    workflow::{Plan, RunOptions, WorkflowState},
};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

pub fn git(repo: &Path, args: &[&str]) -> String {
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

pub struct Fixture {
    pub dir: tempfile::TempDir,
    pub path: PathBuf,
    pub options: RunOptions,
}
impl Fixture {
    pub fn new() -> Self {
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
        let mut nodes = Vec::new();
        for (id, deps) in [
            ("first", vec![]),
            ("left", vec!["first"]),
            ("right", vec!["first"]),
            ("join", vec!["left", "right"]),
        ] {
            let spec = dir.path().join(format!("{id}.md"));
            std::fs::write(&spec, format!("# Spec: Write {id}\n## Goal\nCreate {id}.txt\n## Acceptance Criteria\n- [ ] {id}.txt exists\n")).unwrap();
            std::fs::write(format!("{}.checks.json", spec.display()), serde_json::to_vec(&serde_json::json!({"schema_version":1,"policy_id":"workflow-tests-v1","checks":[{"criterion_id":"criterion-1","criterion_text":format!("{id}.txt exists"),"evaluator_id":"file-v1","command":format!("test -f {id}.txt")}]})).unwrap()).unwrap();
            nodes.push(serde_json::json!({"id":id,"depends_on":deps,"spec":spec,"test_command":format!("test -f {id}.txt"),"owns":[format!("{id}.txt")]}));
        }
        let path = dir.path().join("plan.json");
        std::fs::write(&path, serde_json::to_vec(&serde_json::json!({"schema_version":1,"nodes":nodes,"final_command":"test -f join.txt"})).unwrap()).unwrap();
        let options = RunOptions {
            repo,
            state_dir: dir.path().join("state"),
            runtime: RuntimeId::Custom("fixture".into()),
        };
        Self { dir, path, options }
    }
    pub fn plan(&self) -> Plan {
        Plan::load(&self.path).unwrap()
    }
    pub fn state(&self) -> WorkflowState {
        serde_json::from_slice(&std::fs::read(self.options.state_dir.join("state.json")).unwrap())
            .unwrap()
    }
    pub fn edit(&self, edit: impl FnOnce(&mut serde_json::Value)) {
        let mut value = serde_json::from_slice(&std::fs::read(&self.path).unwrap()).unwrap();
        edit(&mut value);
        std::fs::write(&self.path, serde_json::to_vec(&value).unwrap()).unwrap();
    }
}

pub struct Writer {
    pub calls: AtomicUsize,
    pub fail: bool,
    pub extra: bool,
    pub started: tokio::sync::Notify,
    pub hang: bool,
}
impl Writer {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            calls: AtomicUsize::new(0),
            fail: false,
            extra: false,
            started: tokio::sync::Notify::new(),
            hang: false,
        })
    }
    pub fn count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}
#[async_trait]
impl SliceWorker for Writer {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.started.notify_one();
        if self.hang {
            std::future::pending::<()>().await;
        }
        if self.fail {
            return Err(Error::Execution(
                "injected worker transport failure after dispatch".into(),
            ));
        }
        let id = ["first", "left", "right", "join"]
            .into_iter()
            .find(|id| req.prompt.contains(&format!("Goal: Write {id}")))
            .unwrap();
        if id == "join" {
            assert!(
                req.workspace.join("left.txt").is_file()
                    && req.workspace.join("right.txt").is_file()
            );
        }
        std::fs::write(req.workspace.join(format!("{id}.txt")), id)?;
        if self.extra {
            std::fs::write(req.workspace.join("unowned.txt"), "must reject")?;
        }
        Ok(WorkerResult {
            exit_code: 0,
            final_message: None,
            event_log: req.workspace.join("no-events"),
            usage: Default::default(),
        })
    }
}
