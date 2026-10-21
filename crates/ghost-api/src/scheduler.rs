// scheduler.rs — Bounded trusted-local API scheduler.
//
// Drives Pending jobs through the REAL `ghost_engine::slice::runner::run`
// pipeline (spec -> worktree -> custom-protocol worker -> factory-captured
// diff -> verification -> bounded repair -> retained evidence). No speculative
// workflow engine: jobs actually run.
//
// Invariants:
// - Worker exit 0 is NOT acceptance. Only slice `Verdict::Pass` maps to
//   `JobStatus::Succeeded`; Fail/Escalated map to Failed with evidence refs.
// - All claims and finalizations go through `cas::compare_and_set`
//   (Pending->Running claim; Running->Succeeded/Failed finalize). A stale
//   snapshot returns Ok(false) and NEVER overwrites — in particular a late
//   completion can never overwrite Cancelled.
// - Cancellation reaches worker/verifier futures: each Running job owns a
//   `Notify` + cancelled flag; the execution task selects on it and drops the
//   slice future (whose CustomRuntime child has kill_on_drop(true)).
// - Bounded parallelism (`max_concurrent`), admission cap (`max_queued`),
//   deterministic FIFO fairness (oldest Pending first), no duplicated claims
//   (CAS + in-memory running set).
// - Restart: on start, Running records are reconciled to
//   Failed/interrupted (never fabricated success, never silently re-executed
//   to avoid duplicate effect). Pending jobs remain schedulable.
// - Graceful shutdown cancels/drains active attempts and preserves truth.

use crate::cas;
use crate::scheduler_config::{ExecutionSpec, SchedulerConfig};
use async_trait::async_trait;
use ghost_core::error::{Error, Result};
use ghost_core::ids::JobId;
use ghost_core::job::{Job, JobStatus};
use ghost_core::ports::{EventBus, JobStore, WorkspaceManager};
use ghost_core::runlog::Verdict;
use ghost_core::worker::{NodeBudgets, RuntimeId, WorkerRequest, WorkerResult};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[cfg(test)]
#[path = "scheduler_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "scheduler_fencing_metadata_tests.rs"]
mod fencing_metadata_tests;
#[cfg(test)]
#[path = "scheduler_fencing_tests.rs"]
mod fencing_tests;
#[path = "scheduler_lifecycle.rs"]
mod lifecycle;
#[path = "scheduler_persistence.rs"]
mod persistence;
use persistence::PendingWrite;
#[cfg(test)]
#[path = "scheduler_recovery_shutdown_tests.rs"]
mod recovery_shutdown_tests;
#[cfg(test)]
#[path = "scheduler_red_tests.rs"]
mod red_tests;
#[cfg(test)]
#[path = "ree_tests.rs"]
mod ree_tests;
#[cfg(test)]
#[path = "scheduler_regression_support.rs"]
mod regression_support;
#[cfg(test)]
#[path = "scheduler_regression_tests.rs"]
mod regression_tests;

#[derive(Debug)]
struct RunningEntry {
    claimed: Job,
    cancel: Arc<tokio::sync::Notify>,
    cancelled: Arc<AtomicBool>,
}

/// Bounded scheduler. Shared as `Arc<Scheduler>` inside `AppState`.
pub struct Scheduler {
    store: Arc<dyn JobStore + Send + Sync>,
    workspace_manager: Arc<dyn WorkspaceManager + Send + Sync>,
    event_bus: Arc<dyn EventBus + Send + Sync>,
    config: SchedulerConfig,
    running: tokio::sync::Mutex<HashMap<JobId, RunningEntry>>,
    ree: Option<Arc<crate::ree::ReeConfig>>,
    lifecycle: tokio::sync::Mutex<()>,
    shutdown_serial: tokio::sync::Mutex<()>,
    tasks: tokio::sync::Mutex<HashMap<JobId, tokio::task::JoinHandle<()>>>,
    pending_writes: tokio::sync::Mutex<HashMap<JobId, PendingWrite>>,
    shutdown: AtomicBool,
    bg_handle: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl std::fmt::Debug for Scheduler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scheduler")
            .field("config", &self.config)
            .finish()
    }
}

impl Scheduler {
    pub fn new(
        store: Arc<dyn JobStore + Send + Sync>,
        workspace_manager: Arc<dyn WorkspaceManager + Send + Sync>,
        event_bus: Arc<dyn EventBus + Send + Sync>,
        config: SchedulerConfig,
    ) -> Arc<Self> {
        Self::new_with_ree_config(store, workspace_manager, event_bus, config, None)
    }

    pub fn new_with_ree_config(
        store: Arc<dyn JobStore + Send + Sync>,
        workspace_manager: Arc<dyn WorkspaceManager + Send + Sync>,
        event_bus: Arc<dyn EventBus + Send + Sync>,
        config: SchedulerConfig,
        ree: Option<Arc<crate::ree::ReeConfig>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            store,
            workspace_manager,
            event_bus,
            config,
            ree,
            running: tokio::sync::Mutex::new(HashMap::new()),
            lifecycle: tokio::sync::Mutex::new(()),
            shutdown_serial: tokio::sync::Mutex::new(()),
            tasks: tokio::sync::Mutex::new(HashMap::new()),
            pending_writes: tokio::sync::Mutex::new(HashMap::new()),
            shutdown: AtomicBool::new(false),
            bg_handle: tokio::sync::Mutex::new(None),
        })
    }

    pub fn config(&self) -> &SchedulerConfig {
        &self.config
    }

    pub fn validate_admission(
        &self,
        kind: ghost_core::job::JobType,
        input: &serde_json::Value,
    ) -> Result<()> {
        if !self.config.enabled {
            return Err(Error::Validation("scheduler is disabled".into()));
        }
        if kind == ghost_core::job::JobType::InspectStatic {
            self.ree
                .as_ref()
                .ok_or_else(|| {
                    Error::Validation("static inspection is not configured on this server".into())
                })?
                .request(input)?;
        } else {
            ExecutionSpec::parse(kind, input)?;
        }
        Ok(())
    }

    pub fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    /// Number of locally-tracked running attempts (for tests/admission).
    pub async fn active_count(&self) -> usize {
        self.running.lock().await.len()
    }

    /// Snapshot of locally-tracked running ids (for tests).
    pub async fn running_ids(&self) -> HashSet<JobId> {
        self.running.lock().await.keys().cloned().collect()
    }

    /// Start background scheduling + restart reconciliation. Idempotent.
    pub async fn start(self: &Arc<Self>) -> Result<()> {
        let _lifecycle = self.lifecycle.lock().await;
        if self.shutdown.load(Ordering::SeqCst) {
            return Err(Error::Execution(
                "scheduler has stopped; create a new scheduler to restart".into(),
            ));
        }
        self.config.validate()?;
        if !self.config.enabled {
            return Err(Error::Configuration(
                "scheduler is disabled; enable explicitly with trusted-local acknowledgement"
                    .into(),
            ));
        }
        let mut slot = self.bg_handle.lock().await;
        if slot.is_some() {
            return Ok(());
        }
        self.reconcile_on_startup().await?;
        let weak = Arc::downgrade(self);
        let handle = tokio::spawn(async move {
            loop {
                let Some(sched) = weak.upgrade() else { break };
                if sched.shutdown.load(Ordering::SeqCst) {
                    break;
                }
                sched.tick().await;
                tokio::time::sleep(std::time::Duration::from_millis(150)).await;
            }
        });
        *slot = Some(handle);
        Ok(())
    }

    /// Restart reconciliation: orphaned Running -> Failed/interrupted via CAS.
    /// Pending jobs are left schedulable. Never fabricates success.
    pub async fn reconcile_on_startup(&self) -> Result<()> {
        let jobs = self.store.list().await?;
        for job in jobs {
            if job.status == JobStatus::Running {
                let mut replacement = job.clone();
                replacement.mark_failed("interrupted by restart: orphaned running record reconciled as failed; effect unknown, not re-executed to avoid duplicate effect".to_string());
                // If CAS loses (concurrent cancel won), that truth stands.
                if cas::compare_and_set(&self.store, &job, &replacement).await? {
                    let _ = self
                        .event_bus
                        .publish(ghost_core::event::Event::for_job(
                            ghost_core::event::EventType::JobFailed,
                            job.id,
                        ))
                        .await;
                }
            }
        }
        Ok(())
    }

    /// Request cancellation of a queued or running job. Reaches worker futures
    /// via the per-job Notify. Uses CAS so terminal jobs report conflict and
    /// late completions cannot overwrite Cancelled.
    /// Returns Ok(true) if newly cancelled, Ok(false) if already terminal.
    pub async fn request_cancel(&self, id: JobId) -> Result<bool> {
        for _ in 0..3 {
            let current = self.store.get(id).await?;
            if current.status.is_terminal() {
                return Ok(false);
            }
            let mut replacement = current.clone();
            replacement.mark_cancelled();
            if cas::compare_and_set(&self.store, &current, &replacement).await? {
                self.signal_cancel(&id).await;
                let _ = self
                    .event_bus
                    .publish(ghost_core::event::Event::for_job(
                        ghost_core::event::EventType::JobCancelled,
                        id,
                    ))
                    .await;
                return Ok(true);
            }
        }
        Err(Error::Execution(
            "job changed during cancellation; retry the request".into(),
        ))
    }

    async fn signal_cancel(&self, id: &JobId) {
        if let Some(entry) = self.running.lock().await.get(id) {
            entry.cancelled.store(true, Ordering::SeqCst);
            entry.cancel.notify_one();
        }
    }

    /// One scheduling tick: claim oldest Pending jobs up to free slots.
    async fn tick(self: &Arc<Self>) {
        self.reap_finished().await;
        self.recover_pending().await;
        if self.shutdown.load(Ordering::SeqCst) {
            return;
        }
        let active = self.running.lock().await.len();
        if active >= self.config.max_concurrent {
            return;
        }
        let jobs = match self.store.list().await {
            Ok(j) => j,
            Err(error) => {
                tracing::warn!(error = %error, "job store unavailable; scheduling paused without discarding records");
                return;
            }
        };
        // Deterministic FIFO fairness: oldest Pending first.
        let mut pending: Vec<Job> = jobs
            .into_iter()
            .filter(|j| j.status == JobStatus::Pending)
            .collect();
        pending.sort_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then(a.id.to_string().cmp(&b.id.to_string()))
        });
        let free = self.config.max_concurrent - active;
        let mut claimed = 0;
        for job in pending {
            if claimed >= free {
                break;
            }
            // Skip jobs already tracked locally (prevents duplicated claims
            // between ticks while a claim is in flight).
            if self.running.lock().await.contains_key(&job.id) {
                continue;
            }
            match self.claim(job).await {
                Ok(true) => claimed += 1,
                _ => continue,
            }
        }
    }

    /// Claim one Pending job (CAS) and spawn its execution task.
    /// Returns Ok(true) if claimed (task spawned).
    async fn claim(self: &Arc<Self>, expected: Job) -> Result<bool> {
        // Stop is linearized against the entire claim/register/spawn sequence.
        let _lifecycle = self.lifecycle.lock().await;
        {
            let entries = self.running.lock().await;
            if self.shutdown.load(Ordering::SeqCst)
                || entries.len() >= self.config.max_concurrent
                || entries.contains_key(&expected.id)
            {
                return Ok(false);
            }
        }
        if expected.status != JobStatus::Pending {
            return Ok(false);
        }
        // Defensive: input must still parse, else fail honestly instead of spinning.
        if self
            .validate_admission(expected.job_type, &expected.input)
            .is_err()
        {
            let mut replacement = expected.clone();
            replacement.mark_failed("job input no longer executable (spec/config missing or invalid); failing without execution".to_string());
            let _ = cas::compare_and_set(&self.store, &expected, &replacement).await?;
            return Ok(false);
        }
        let mut running = expected.clone();
        running.mark_running();
        if !cas::compare_and_set(&self.store, &expected, &running).await? {
            return Ok(false); // Lost race (cancelled or claimed elsewhere).
        }
        let cancel = Arc::new(tokio::sync::Notify::new());
        let cancelled = Arc::new(AtomicBool::new(false));
        self.running.lock().await.insert(
            running.id,
            RunningEntry {
                claimed: running.clone(),
                cancel: cancel.clone(),
                cancelled: cancelled.clone(),
            },
        );
        let _ = self
            .event_bus
            .publish(ghost_core::event::Event::for_job(
                ghost_core::event::EventType::JobStarted,
                running.id,
            ))
            .await;
        let this = Arc::clone(self);
        let id = running.id;
        let mut tasks = self.tasks.lock().await;
        let handle = tokio::spawn(async move {
            this.execute_job(running, cancel, cancelled).await;
        });
        tasks.insert(id, handle);
        Ok(true)
    }

    async fn run_inspection(
        &self,
        job: &Job,
        cancel: Arc<tokio::sync::Notify>,
        cancelled: Arc<AtomicBool>,
    ) -> std::result::Result<Completed, Cancelled> {
        let result: anyhow::Result<ghost_ree::factory::FactoryReceipt> = async {
            let ree = self
                .ree
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("static inspection is not configured"))?;
            let request = ree.request(&job.input)?;
            let flag = cancelled.clone();
            let cancellation: ghost_ree::factory::Cancellation = Box::pin(async move {
                if !flag.load(Ordering::SeqCst) {
                    cancel.notified().await;
                }
            });
            ghost_ree::factory::inspect_in_factory_with_id(
                &ree.provider,
                &request,
                cancellation,
                job.id,
            )
            .await
        }
        .await;
        if cancelled.load(Ordering::SeqCst) {
            return Err(Cancelled);
        }
        match result {
            Ok(receipt) => {
                let complete = matches!(
                    receipt.state,
                    ghost_core::runlog::InvestigationState::Complete
                );
                let error = receipt.error.clone();
                let value = crate::ree::inspection_result(receipt);
                if complete {
                    Ok(Completed::Passed { result: value })
                } else {
                    Ok(Completed::Failed {
                        error: error.unwrap_or_else(|| "static inspection did not complete".into()),
                        result: Some(value),
                    })
                }
            }
            Err(error) => Ok(Completed::Failed {
                error: format!("static inspection: {error:#}"),
                result: self.retained_job_result(job, "fail"),
            }),
        }
    }

    /// Select the job's own record layout; inspection records are never builder verdicts.
    fn retained_job_result(&self, job: &Job, verdict: &str) -> Option<serde_json::Value> {
        if job.job_type == ghost_core::job::JobType::InspectStatic {
            let ree = self.ree.as_ref()?;
            ghost_ree::factory::verify_investigation(&ree.record_root, job.id)
                .ok()
                .map(crate::ree::inspection_result)
        } else {
            self.retained_result(job.id, verdict)
        }
    }

    fn retained_result(&self, id: JobId, verdict: &str) -> Option<serde_json::Value> {
        let log = self.config.runs_dir.join(format!("{id}.jsonl"));
        if !log.is_file() {
            return None;
        }
        let mut result = serde_json::json!({"verdict": verdict, "run_log": std::path::absolute(&log).ok()?.to_string_lossy()});
        let metadata_path = log.with_extension("terminal.json");
        let metadata = std::fs::read(&metadata_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
        let capture_status = metadata
            .as_ref()
            .and_then(|value| value["status"].as_str())
            .unwrap_or("unavailable");
        result["capture_status"] = serde_json::json!(capture_status);
        for (key, extension) in [
            ("evidence", "evidence.md"),
            ("patch", "patch"),
            ("terminal_metadata", "terminal.json"),
        ] {
            if key == "patch" && capture_status != "captured" {
                continue;
            }
            let path = log.with_extension(extension);
            if path.is_file() {
                result[key] = serde_json::json!(std::path::absolute(path).ok()?.to_string_lossy());
            }
        }
        if let Some(metadata) = &metadata {
            for key in ["capture_error", "quarantine_error"] {
                if metadata.get(key).is_some_and(|value| !value.is_null()) {
                    result[key] = metadata[key].clone();
                }
            }
        }
        if let Some(path) = read_worktree_hint(&log) {
            result["worktree"] = serde_json::json!(path);
        }
        Some(result)
    }

    /// Run the real slice with cancellation. `Err(Cancelled)` = cancelled (no finalize).
    async fn run_slice(
        &self,
        job: &Job,
        cancel: Arc<tokio::sync::Notify>,
        cancelled: Arc<AtomicBool>,
    ) -> std::result::Result<Completed, Cancelled> {
        if cancelled.load(Ordering::SeqCst) {
            return Err(Cancelled);
        }
        if job.job_type == ghost_core::job::JobType::InspectStatic {
            return self.run_inspection(job, cancel, cancelled).await;
        }
        let spec = match ExecutionSpec::parse(job.job_type, &job.input) {
            Ok(s) => s,
            Err(e) => {
                return Ok(Completed::Failed {
                    error: format!("execution error: {}", e),
                    result: None,
                })
            }
        };
        // Workspace creation is non-fatal (record already Running); slice still runs.
        let _ = self.workspace_manager.create(job.id).await;
        // Resolve worker executable before spawning (absolute when a file).
        let program = if std::path::Path::new(&spec.worker_program).is_file() {
            std::fs::canonicalize(&spec.worker_program)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| spec.worker_program.clone())
        } else {
            spec.worker_program.clone()
        };
        let mut registry = HashMap::new();
        registry.insert(
            spec.runtime_name.clone(),
            (program, spec.worker_args.clone()),
        );
        let runtime = ghost_runtime::CustomRuntime::new(registry);
        let bridge = SupervisedBridge {
            runtime,
            wall_clock_secs: spec.worker_timeout_secs,
            cancel: cancel.clone(),
            cancelled: cancelled.clone(),
        };
        let runs_dir = self.config.runs_dir.clone();
        let cfg = ghost_engine::slice::runner::SliceRunnerConfig {
            repo: spec.repo.clone(),
            spec_path: spec.spec_path.clone(),
            test_command: spec.test_command.clone(),
            runtime: RuntimeId::Custom(spec.runtime_name.clone()),
            branch_prefix: self.config.branch_prefix.clone(),
            runs_dir,
        };
        let flag = cancelled.clone();
        let cancellation: ghost_engine::slice::runner::RunCancellation = Box::pin(async move {
            if flag.load(Ordering::SeqCst) {
                return;
            }
            cancel.notified().await;
        });
        let outcome = ghost_engine::slice::runner::run_controlled(
            cfg,
            Arc::new(bridge),
            Some(job.id),
            Some(cancellation),
        )
        .await;
        // A cancellation that arrived concurrently with completion must still win:
        // never report success over a requested cancel.
        if cancelled.load(Ordering::SeqCst) {
            return Err(Cancelled);
        }
        match outcome {
            Ok(o) => {
                let evidence = o.run_log_path.with_extension("evidence.md");
                let patch = o.run_log_path.with_extension("patch");
                let worktree = read_worktree_hint(&o.run_log_path).unwrap_or_default();
                match o.verdict {
                    Verdict::Pass => {
                        let result = serde_json::json!({
                            "verdict": "pass",
                            "run_log": o.run_log_path.to_string_lossy(),
                            "evidence": evidence.to_string_lossy(),
                            "patch": patch.to_string_lossy(),
                            "branch": format!("{}{}", self.config.branch_prefix,
                                o.run_log_path.file_stem().unwrap_or_default().to_string_lossy()),
                            "worktree": worktree,
                        });
                        Ok(Completed::Passed { result })
                    }
                    Verdict::Fail | Verdict::Escalated => {
                        let name = match o.verdict {
                            Verdict::Pass => "pass",
                            Verdict::Fail => "fail",
                            Verdict::Escalated => "escalated",
                        };
                        let result = serde_json::json!({
                            "verdict": name,
                            "run_log": o.run_log_path.to_string_lossy(),
                            "evidence": evidence.to_string_lossy(),
                            "patch": patch.to_string_lossy(),
                        });
                        // Worker exit 0 is NOT acceptance: any non-Pass is failure.
                        Ok(Completed::Failed {
                            error: format!(
                                "verification did not pass (verdict: {}); run log: {}",
                                name,
                                o.run_log_path.display()
                            ),
                            result: Some(result),
                        })
                    }
                }
            }
            Err(e) => {
                if cancelled.load(Ordering::SeqCst) {
                    return Err(Cancelled);
                }
                let msg = e.to_string();
                Ok(Completed::Failed {
                    error: format!("execution error: {}", msg),
                    result: self.retained_result(job.id, "fail"),
                })
            }
        }
    }
}

enum Completed {
    Passed {
        result: serde_json::Value,
    },
    Failed {
        error: String,
        result: Option<serde_json::Value>,
    },
}

#[derive(Debug)]
struct Cancelled;

/// Best-effort: recover the retained worktree path from the run log's
/// `worktree_created` event so `Job.result` can reference it.
fn read_worktree_hint(run_log: &std::path::Path) -> Option<String> {
    let content = std::fs::read_to_string(run_log).ok()?;
    for line in content.lines() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
            if v.get("kind").and_then(|k| k.as_str()) == Some("worktree_created") {
                if let Some(p) = v.get("path").and_then(|p| p.as_str()) {
                    return Some(p.to_string());
                }
            }
        }
    }
    None
}

/// SliceWorker bridge: runtime adapter + Supervisor timeouts + cancellation.
///
/// Uses the `CustomRuntime` adapter for spawning and Supervisor-style
/// wall-clock enforcement, extended with a cancellation Notify + flag so
/// `cancel_job` reaches the worker future (whose direct child has
/// kill_on_drop(true)). Dropping the spawn future on cancel terminates the
/// direct child; verifier/shell descendants beyond the direct child are a
/// documented non-goal (see WORK-STATUS gap 2).
struct SupervisedBridge {
    runtime: ghost_runtime::CustomRuntime,
    wall_clock_secs: u64,
    cancel: Arc<tokio::sync::Notify>,
    cancelled: Arc<AtomicBool>,
}

#[async_trait]
impl ghost_engine::slice::runner::SliceWorker for SupervisedBridge {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        use ghost_runtime::worker::WorkerRuntime;
        if self.cancelled.load(Ordering::SeqCst) {
            return Err(Error::Execution(
                "job cancelled before worker dispatch".into(),
            ));
        }
        let mut budgets: NodeBudgets = req.budgets.clone();
        budgets.wall_clock_secs = budgets.wall_clock_secs.min(self.wall_clock_secs);
        // Supervisor bridge: map budgets into a wall-clock deadline the same
        // way `Supervisor::from_budgets` does, then enforce it here so
        // cancellation can also reach the worker future.
        let wall_clock = std::time::Duration::from_secs(budgets.wall_clock_secs.max(1));
        let supervisor = ghost_runtime::worker::Supervisor::from_budgets(budgets);
        let _ = supervisor; // Budgets mapped above; timeout enforced below with cancel.
        let (future, handle) = self.runtime.spawn(req);
        tokio::pin!(future);
        tokio::select! {
            biased;
            _ = self.cancel.notified() => {
                self.cancelled.store(true, Ordering::SeqCst);
                handle.kill.kill();
                Err(Error::Execution("job cancelled; worker termination requested".into()))
            }
            res = tokio::time::timeout(wall_clock, &mut future) => {
                match res {
                    Ok(r) => r,
                    Err(_) => {
                        handle.kill.kill();
                        Err(Error::Execution("worker timed out (wall clock)".into()))
                    }
                }
            }
        }
    }
}

/// Test-only helper: wait until a job reaches a terminal state or timeout.
pub async fn wait_for_terminal(
    store: &Arc<dyn JobStore + Send + Sync>,
    id: JobId,
    timeout_ms: u64,
) -> Option<Job> {
    let start = std::time::Instant::now();
    loop {
        if let Ok(job) = store.get(id).await {
            if job.status.is_terminal() {
                return Some(job);
            }
        }
        if start.elapsed().as_millis() as u64 > timeout_ms {
            return None;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}
