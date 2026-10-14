use super::*;
use ghost_core::event::EventType;
use ghost_core::job::JobType;
use ghost_runtime::{FileJobStore, InMemoryEventBus, LocalWorkspaceManager};
use std::path::Path;

fn scheduler(root: &Path, store: Arc<dyn JobStore>, bus: Arc<dyn EventBus>) -> Arc<Scheduler> {
    Scheduler::new(
        store,
        Arc::new(LocalWorkspaceManager::new(root.join("workspaces"))),
        bus,
        SchedulerConfig::default(),
    )
}

#[tokio::test]
async fn preexisting_cancellation_wins_before_input_validation() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(FileJobStore::new(root.path().join("jobs")));
    let bus = Arc::new(InMemoryEventBus::new(10));
    let sched = scheduler(root.path(), store, bus);
    let job = Job::new(JobType::Generate, serde_json::json!({}));
    let outcome = sched
        .run_slice(
            &job,
            Arc::new(tokio::sync::Notify::new()),
            Arc::new(AtomicBool::new(true)),
        )
        .await;
    assert!(
        matches!(outcome, Err(Cancelled)),
        "cancelled work entered the execution path"
    );
}

struct CancelBeforeFinalize(FileJobStore);
#[async_trait]
impl JobStore for CancelBeforeFinalize {
    async fn create(&self, job: &Job) -> Result<()> {
        self.0.create(job).await
    }
    async fn get(&self, id: JobId) -> Result<Job> {
        self.0.get(id).await
    }
    async fn update(&self, job: &Job) -> Result<()> {
        self.0.update(job).await
    }
    async fn list(&self) -> Result<Vec<Job>> {
        self.0.list().await
    }
    async fn delete(&self, id: JobId) -> Result<()> {
        self.0.delete(id).await
    }
    async fn exists(&self, id: JobId) -> bool {
        self.0.exists(id).await
    }
    async fn compare_and_set(&self, expected: &Job, replacement: &Job) -> Result<bool> {
        if expected.status == JobStatus::Running && replacement.status == JobStatus::Failed {
            let mut cancelled = expected.clone();
            cancelled.mark_cancelled();
            assert!(self.0.compare_and_set(expected, &cancelled).await?);
        }
        self.0.compare_and_set(expected, replacement).await
    }
}

#[tokio::test]
async fn lost_finalize_cas_cannot_publish_failed_event() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(CancelBeforeFinalize(FileJobStore::new(
        root.path().join("jobs"),
    )));
    let bus = Arc::new(InMemoryEventBus::new(10));
    let mut events = bus.subscribe().await;
    let sched = scheduler(root.path(), store.clone(), bus);
    let mut job = Job::new(JobType::Generate, serde_json::json!({}));
    job.mark_running();
    store.create(&job).await.unwrap();
    sched
        .execute_job(
            job.clone(),
            Arc::new(tokio::sync::Notify::new()),
            Arc::new(AtomicBool::new(false)),
        )
        .await;
    assert_eq!(
        store.get(job.id).await.unwrap().status,
        JobStatus::Cancelled
    );
    assert!(
        events.try_recv().is_err(),
        "lost CAS emitted fabricated completion/failure provenance"
    );
}

#[tokio::test]
async fn reconciliation_emits_only_committed_failure_events() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(CancelBeforeFinalize(FileJobStore::new(
        root.path().join("jobs"),
    )));
    let bus = Arc::new(InMemoryEventBus::new(10));
    let mut events = bus.subscribe().await;
    let sched = scheduler(root.path(), store.clone(), bus);
    let mut job = Job::new(JobType::Generate, serde_json::json!({}));
    job.mark_running();
    store.create(&job).await.unwrap();
    sched.reconcile_on_startup().await.unwrap();
    assert_eq!(
        store.get(job.id).await.unwrap().status,
        JobStatus::Cancelled
    );
    assert!(
        !matches!(
            events.try_recv().ok().map(|e| e.event_type),
            Some(EventType::JobFailed)
        ),
        "reconciliation published failure without committing it"
    );
}

#[tokio::test]
async fn worker_name_containing_cancelled_is_an_execution_failure() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    for args in [
        vec!["init"],
        vec!["config", "user.name", "Ghost regression"],
        vec!["config", "user.email", "probe@localhost"],
        vec!["config", "commit.gpgsign", "false"],
    ] {
        assert!(ghost_engine::slice::shell::git(&repo, &args)
            .await
            .unwrap()
            .status
            .success());
    }
    std::fs::write(repo.join("README.md"), "fixture\n").unwrap();
    for args in [vec!["add", "README.md"], vec!["commit", "-qm", "fixture"]] {
        assert!(ghost_engine::slice::shell::git(&repo, &args)
            .await
            .unwrap()
            .status
            .success());
    }
    let spec = root.path().join("spec.md");
    std::fs::write(&spec, "# Spec: greeting\n## Goal\nCreate greeting.txt.\n## Acceptance Criteria\n- [ ] greeting.txt contains hello\n").unwrap();
    std::fs::write(
        format!("{}.checks.json", spec.display()),
        serde_json::to_vec(&serde_json::json!({
            "schema_version":1, "policy_id":"trusted-local-missing-worker-fixture-v1",
            "checks":[{"criterion_id":"criterion-1", "criterion_text":"greeting.txt contains hello",
                "evaluator_id":"local-greeting-content-v1", "command":"grep -qx hello greeting.txt"}]
        })).unwrap(),
    ).unwrap();
    let store = Arc::new(FileJobStore::new(root.path().join("jobs")));
    let sched = Scheduler::new(
        store.clone(),
        Arc::new(LocalWorkspaceManager::new(root.path().join("workspaces"))),
        Arc::new(InMemoryEventBus::new(10)),
        SchedulerConfig::enabled_with_bounds(1, 4, root.path().join("runs")).unwrap(),
    );
    let mut job = Job::new(
        JobType::Generate,
        serde_json::json!({
            "spec_path": spec, "repo": repo, "test_cmd": "exit 0",
            "runtime": "custom:fixture", "worker_program": "cancelled-worker-fixture-that-does-not-exist",
            "worker_arg": [], "worker_timeout_secs": 10, "allow_trusted_local": true,
        }),
    );
    job.mark_running();
    store.create(&job).await.unwrap();
    sched
        .execute_job(
            job.clone(),
            Arc::new(tokio::sync::Notify::new()),
            Arc::new(AtomicBool::new(false)),
        )
        .await;
    let persisted = store.get(job.id).await.unwrap();
    assert_eq!(
        persisted.status,
        JobStatus::Failed,
        "ordinary worker error was mistaken for cancellation: {:?}",
        persisted.error
    );
    assert!(persisted
        .error
        .as_deref()
        .unwrap_or_default()
        .contains("cancelled-worker-fixture"));
    assert!(
        persisted.result.is_some(),
        "failure evidence was not retained"
    );
}
