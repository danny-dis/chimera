use super::*;
use ghost_core::job::JobType;
use ghost_runtime::{FileJobStore, InMemoryEventBus, LocalWorkspaceManager};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicUsize;
use tokio::sync::{Notify, Semaphore};

pub(super) struct Gate {
    pub entered: Notify,
    pub release: Semaphore,
}
impl Gate {
    pub fn new() -> Self {
        Self {
            entered: Notify::new(),
            release: Semaphore::new(0),
        }
    }
    async fn wait(&self) {
        self.entered.notify_one();
        self.release.acquire().await.unwrap().forget();
    }
}

pub(super) struct FaultStore {
    pub inner: FileJobStore,
    pub read_faults: AtomicUsize,
    pub finalize_faults: AtomicUsize,
    pub cancel_faults: AtomicUsize,
    pub cancel_on_fault: AtomicBool,
    pub claim_gate: Option<(Arc<Gate>, bool)>,
    pub read_gate: Option<Arc<Gate>>,
    read_gated: AtomicBool,
    pub finalize_calls: AtomicUsize,
}
impl FaultStore {
    pub fn new(root: &Path) -> Self {
        Self {
            inner: FileJobStore::new(root.join("jobs")),
            read_faults: AtomicUsize::new(0),
            finalize_faults: AtomicUsize::new(0),
            cancel_faults: AtomicUsize::new(0),
            cancel_on_fault: AtomicBool::new(false),
            claim_gate: None,
            read_gate: None,
            read_gated: AtomicBool::new(false),
            finalize_calls: AtomicUsize::new(0),
        }
    }
    fn consume(counter: &AtomicUsize) -> bool {
        let mut current = counter.load(Ordering::SeqCst);
        while current != 0 {
            match counter.compare_exchange_weak(
                current,
                current - 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => return true,
                Err(observed) => current = observed,
            }
        }
        false
    }
}
#[test]
fn fault_counter_consumes_exactly_its_budget_without_underflow() {
    let counter = AtomicUsize::new(2);
    assert!(FaultStore::consume(&counter));
    assert_eq!(counter.load(Ordering::SeqCst), 1);
    assert!(FaultStore::consume(&counter));
    assert!(!FaultStore::consume(&counter));
    assert_eq!(counter.load(Ordering::SeqCst), 0);
    let maximum = AtomicUsize::new(usize::MAX);
    assert!(FaultStore::consume(&maximum));
    assert_eq!(maximum.load(Ordering::SeqCst), usize::MAX - 1);
}

#[async_trait]
impl JobStore for FaultStore {
    async fn create(&self, job: &Job) -> Result<()> {
        self.inner.create(job).await
    }
    async fn get(&self, id: JobId) -> Result<Job> {
        if Self::consume(&self.read_faults) {
            return Err(Error::Execution("injected post-claim read fault".into()));
        }
        if let Some(gate) = &self.read_gate {
            if !self.read_gated.swap(true, Ordering::SeqCst) {
                gate.wait().await;
            }
        }
        self.inner.get(id).await
    }
    async fn update(&self, job: &Job) -> Result<()> {
        self.inner.update(job).await
    }
    async fn list(&self) -> Result<Vec<Job>> {
        self.inner.list().await
    }
    async fn delete(&self, id: JobId) -> Result<()> {
        self.inner.delete(id).await
    }
    async fn exists(&self, id: JobId) -> bool {
        self.inner.exists(id).await
    }
    async fn compare_and_set(&self, expected: &Job, replacement: &Job) -> Result<bool> {
        if expected.status == JobStatus::Running
            && replacement.status == JobStatus::Cancelled
            && Self::consume(&self.cancel_faults)
        {
            return Err(Error::Execution(
                "injected shutdown cancellation CAS fault".into(),
            ));
        }
        let claim =
            expected.status == JobStatus::Pending && replacement.status == JobStatus::Running;
        if claim {
            if let Some((gate, false)) = &self.claim_gate {
                gate.wait().await;
            }
        }
        if expected.status == JobStatus::Running
            && matches!(replacement.status, JobStatus::Succeeded | JobStatus::Failed)
        {
            self.finalize_calls.fetch_add(1, Ordering::SeqCst);
            if Self::consume(&self.finalize_faults) {
                if self.cancel_on_fault.load(Ordering::SeqCst) {
                    let mut cancelled = expected.clone();
                    cancelled.mark_cancelled();
                    assert!(self.inner.compare_and_set(expected, &cancelled).await?);
                }
                return Err(Error::Execution("injected terminal CAS fault".into()));
            }
        }
        let result = self.inner.compare_and_set(expected, replacement).await;
        if claim {
            if let Some((gate, true)) = &self.claim_gate {
                gate.wait().await;
            }
        }
        result
    }
}

pub(super) fn configured(root: &Path, store: Arc<dyn JobStore>) -> Arc<Scheduler> {
    Scheduler::new(
        store,
        Arc::new(LocalWorkspaceManager::new(root.join("workspaces"))),
        Arc::new(InMemoryEventBus::new(32)),
        SchedulerConfig::enabled_with_bounds(1, 4, root.join("runs")).unwrap(),
    )
}

pub(super) async fn within<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(std::time::Duration::from_secs(20), future)
        .await
        .expect("regression timed out")
}

pub(super) struct Fixture {
    pub root: tempfile::TempDir,
    pub job: Job,
    pub launches: PathBuf,
    pub heartbeat: PathBuf,
}
impl Fixture {
    pub fn new(sleep: bool) -> Self {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        for args in [
            vec!["init"],
            vec!["config", "user.name", "regression"],
            vec!["config", "user.email", "test@localhost"],
            vec!["config", "commit.gpgsign", "false"],
        ] {
            git(&repo, &args);
        }
        std::fs::write(repo.join("README.md"), "base\n").unwrap();
        git(&repo, &["add", "README.md"]);
        git(&repo, &["commit", "-qm", "base"]);
        let spec = root.path().join("spec.md");
        std::fs::write(&spec, "# Spec: candidate\n## Goal\nWrite added.txt\n## Acceptance Criteria\n- [ ] added.txt exists\n## Out of Scope\n- publishing\n").unwrap();
        std::fs::write(
            format!("{}.checks.json", spec.display()),
            serde_json::to_vec(&serde_json::json!({
                "schema_version":1, "policy_id":"trusted-local-scheduler-fixture-v1",
                "checks":[{"criterion_id":"criterion-1", "criterion_text":"added.txt exists",
                    "evaluator_id":"local-added-file-v1", "command":"[ -f added.txt ]"}]
            }))
            .unwrap(),
        )
        .unwrap();
        let launches = root.path().join("launches.txt");
        let heartbeat = root.path().join("heartbeat.txt");
        let script = root.path().join("worker.py");
        std::fs::write(&script, format!(
            "import sys,json,pathlib,time\njson.load(sys.stdin)\np=pathlib.Path(sys.argv[1])\nwith p.open('a') as f: f.write('launch\\n')\npathlib.Path('added.txt').write_text('retained\\n')\nh=pathlib.Path(sys.argv[2])\n{}\n",
            if sleep { "while True:\n h.write_text(str(time.time_ns()))\n time.sleep(0.02)" }
            else { r#"import subprocess
subprocess.run(['git','config','filter.capture-error.required','true'],check=True)
subprocess.run(['git','config','filter.capture-error.clean','ghost-fixture-missing-clean-filter'],check=True)
pathlib.Path('.gitattributes').write_text('added.txt filter=capture-error\n')"# })).unwrap();
        let job = Job::new(
            JobType::Generate,
            serde_json::json!({
                "spec_path":spec, "repo":repo, "test_cmd":"exit 0", "runtime":"custom:fixture",
                "worker_program":"python", "worker_arg":[script, launches, heartbeat],
                "worker_timeout_secs":30, "allow_trusted_local":true,
            }),
        );
        Self {
            root,
            job,
            launches,
            heartbeat,
        }
    }
    pub async fn ready(&self) {
        within(async {
            while !self.heartbeat.is_file() {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await;
    }
    pub fn launch_count(&self) -> usize {
        std::fs::read_to_string(&self.launches)
            .unwrap_or_default()
            .lines()
            .count()
    }
}
fn git(repo: &Path, args: &[&str]) {
    let output = std::process::Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
