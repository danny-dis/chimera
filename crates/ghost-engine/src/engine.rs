// engine.rs - Engine orchestration
//
// The engine plans a job into tasks and executes them through a TaskExecutor.
// It never reports success for work that did not run: with no executor wired
// up, a job fails with an explicit "no executor" error rather than pretending
// to have completed.

use async_trait::async_trait;
use ghost_core::error::{Error, Result};
use ghost_core::job::Job;
use tracing::{info, warn};

/// Executes one planned task and returns its output.
///
/// The real worker/verification machinery lands behind this port in later
/// phases; the engine only depends on the contract.
#[async_trait]
pub trait TaskExecutor: Send + Sync {
    /// Run a task. `Ok(value)` is the task's output; `Err` fails the task.
    async fn run(&self, job: &Job, task: &PlannedTask) -> Result<serde_json::Value>;
}

/// The Ghost Factory engine
pub struct Engine {
    name: String,
    executor: Option<Box<dyn TaskExecutor>>,
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Engine")
            .field("name", &self.name)
            .field("has_executor", &self.executor.is_some())
            .finish()
    }
}

impl Engine {
    /// Create a new engine with no executor attached.
    ///
    /// `execute` on an executor-less engine fails explicitly — this is
    /// deliberate, so a misconfigured engine cannot silently "succeed".
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            executor: None,
        }
    }

    /// Create an engine that runs tasks through `executor`.
    pub fn with_executor(name: impl Into<String>, executor: Box<dyn TaskExecutor>) -> Self {
        Self {
            name: name.into(),
            executor: Some(executor),
        }
    }

    /// Get the engine name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// True if an executor is attached.
    pub fn has_executor(&self) -> bool {
        self.executor.is_some()
    }

    /// Plan a job — decompose into tasks.
    ///
    /// One task per job for now; decomposition lands with the workflow
    /// compiler. The task type is derived from the job type so the plan is
    /// at least semantically meaningful.
    pub fn plan(&self, job: &Job) -> Result<Vec<PlannedTask>> {
        info!(job_id = %job.id, "Planning job");

        let task_type = match job.job_type {
            ghost_core::job::JobType::InspectStatic => {
                return Err(Error::Configuration("static inspections require the REE dispatcher, not a builder executor".into()));
            }
            ghost_core::job::JobType::Analyze => TaskType::Analysis,
            ghost_core::job::JobType::Generate | ghost_core::job::JobType::Modify => {
                TaskType::Implementation
            }
            ghost_core::job::JobType::Verify => TaskType::Testing,
            ghost_core::job::JobType::Repair => TaskType::Repair,
            ghost_core::job::JobType::Transform => TaskType::Implementation,
            ghost_core::job::JobType::Maintain => TaskType::Maintenance,
        };

        let task = PlannedTask {
            task_type,
            description: format!("Execute {} job {}", job.job_type, job.id),
            dependencies: vec![],
        };

        Ok(vec![task])
    }

    /// Execute a job: plan, then run each task through the executor.
    ///
    /// Status is set from what actually happened. On any task error the job is
    /// marked Failed with the error recorded.
    pub async fn execute(&self, job: &mut Job) -> Result<()> {
        info!(job_id = %job.id, "Executing job");
        if job.job_type == ghost_core::job::JobType::InspectStatic {
            let message = "static inspections require the REE dispatcher, not a builder executor";
            job.mark_failed(message);
            return Err(Error::Configuration(message.into()));
        }
        job.mark_running();

        let Some(executor) = self.executor.as_ref() else {
            let msg = format!(
                "engine '{}' has no TaskExecutor attached; refusing to report success for job {}",
                self.name, job.id
            );
            warn!(job_id = %job.id, "{}", msg);
            job.mark_failed(msg.clone());
            return Err(Error::Configuration(msg));
        };

        let tasks = self.plan(job)?;
        let mut outputs = Vec::with_capacity(tasks.len());

        for task in &tasks {
            match executor.run(job, task).await {
                Ok(output) => outputs.push(output),
                Err(e) => {
                    let msg = format!("task '{}' failed: {}", task.description, e);
                    warn!(job_id = %job.id, "{}", msg);
                    job.mark_failed(msg);
                    return Err(e);
                }
            }
        }

        job.mark_succeeded(serde_json::json!({
            "tasks_run": tasks.len(),
            "outputs": outputs,
        }));
        info!(job_id = %job.id, tasks = tasks.len(), "Job succeeded");
        Ok(())
    }
}

/// A task that has been planned but not yet started
#[derive(Debug, Clone)]
pub struct PlannedTask {
    pub task_type: TaskType,
    pub description: String,
    pub dependencies: Vec<String>,
}

/// Type of task for planning
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskType {
    Analysis,
    Implementation,
    Testing,
    Repair,
    Maintenance,
    Review,
    Deployment,
}

impl std::fmt::Display for TaskType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskType::Analysis => write!(f, "analysis"),
            TaskType::Implementation => write!(f, "implementation"),
            TaskType::Testing => write!(f, "testing"),
            TaskType::Repair => write!(f, "repair"),
            TaskType::Maintenance => write!(f, "maintenance"),
            TaskType::Review => write!(f, "review"),
            TaskType::Deployment => write!(f, "deployment"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::job::{JobStatus, JobType};

    /// Records the tasks it was asked to run and returns a fixed output.
    struct RecordingExecutor {
        seen: std::sync::Mutex<Vec<String>>,
        fail: bool,
    }

    impl RecordingExecutor {
        fn ok() -> Self {
            Self {
                seen: std::sync::Mutex::new(Vec::new()),
                fail: false,
            }
        }
        fn failing() -> Self {
            Self {
                seen: std::sync::Mutex::new(Vec::new()),
                fail: true,
            }
        }
        fn seen(&self) -> Vec<String> {
            self.seen.lock().unwrap().clone()
        }
    }

    #[async_trait]
    impl TaskExecutor for RecordingExecutor {
        async fn run(&self, _job: &Job, task: &PlannedTask) -> Result<serde_json::Value> {
            self.seen.lock().unwrap().push(task.description.clone());
            if self.fail {
                Err(Error::Execution("boom".into()))
            } else {
                Ok(serde_json::json!({"ran": task.task_type.to_string()}))
            }
        }
    }

    #[test]
    fn engine_has_name() {
        let engine = Engine::new("test");
        assert_eq!(engine.name(), "test");
        assert!(!engine.has_executor());
    }

    #[test]
    fn plan_returns_tasks() {
        let engine = Engine::new("test");
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        let tasks = engine.plan(&job).unwrap();
        assert!(!tasks.is_empty());
    }

    #[test]
    fn plan_maps_job_type_to_task_type() {
        let engine = Engine::new("test");
        let cases = [
            (JobType::Analyze, TaskType::Analysis),
            (JobType::Generate, TaskType::Implementation),
            (JobType::Modify, TaskType::Implementation),
            (JobType::Verify, TaskType::Testing),
            (JobType::Repair, TaskType::Repair),
            (JobType::Maintain, TaskType::Maintenance),
        ];
        for (jt, expected) in cases {
            let job = Job::new(jt, serde_json::json!({}));
            let tasks = engine.plan(&job).unwrap();
            assert_eq!(tasks[0].task_type, expected, "job type {}", jt);
        }
    }

    #[tokio::test]
    async fn execute_without_executor_fails_loudly() {
        let engine = Engine::new("test");
        let mut job = Job::new(JobType::Analyze, serde_json::json!({}));
        let err = engine.execute(&mut job).await.unwrap_err();
        assert!(err.to_string().contains("no TaskExecutor"));
        // Critically: the job is Failed, NOT Succeeded.
        assert_eq!(job.status, JobStatus::Failed);
        assert!(job.error.is_some());
    }

    #[tokio::test]
    async fn execute_runs_planned_tasks_and_succeeds() {
        let exec = std::sync::Arc::new(RecordingExecutor::ok());
        struct Shared(std::sync::Arc<RecordingExecutor>);
        #[async_trait]
        impl TaskExecutor for Shared {
            async fn run(&self, job: &Job, task: &PlannedTask) -> Result<serde_json::Value> {
                self.0.run(job, task).await
            }
        }
        let engine = Engine::with_executor("test", Box::new(Shared(exec.clone())));
        let mut job = Job::new(JobType::Generate, serde_json::json!({}));
        engine.execute(&mut job).await.unwrap();

        assert_eq!(job.status, JobStatus::Succeeded);
        assert_eq!(exec.seen().len(), 1);
        let result = job.result.unwrap();
        assert_eq!(result["tasks_run"], 1);
    }

    #[tokio::test]
    async fn execute_marks_job_failed_when_a_task_fails() {
        let engine = Engine::with_executor("test", Box::new(RecordingExecutor::failing()));
        let mut job = Job::new(JobType::Verify, serde_json::json!({}));
        let err = engine.execute(&mut job).await.unwrap_err();
        assert_eq!(err.to_string(), "Execution error: boom");
        assert_eq!(job.status, JobStatus::Failed);
        assert!(job.error.as_ref().unwrap().contains("boom"));
        // A failed job must not carry a success result.
        assert!(job.result.is_none());
    }
}
