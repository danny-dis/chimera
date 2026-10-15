// job.rs - Job, Task, and related domain objects

use crate::ids::{JobId, TaskId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// === Job Types ===

/// The type of operation a job represents
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum JobType {
    /// Authorized static inspection; never a builder execution or reconstruction verdict.
    InspectStatic,
    /// Analyze a repository
    Analyze,
    /// Generate a new application
    Generate,
    /// Modify an existing repository
    Modify,
    /// Run verification (tests, checks)
    Verify,
    /// Repair failing tests
    Repair,
    /// Transform/migrate software
    Transform,
    /// Maintain a repository
    Maintain,
}

impl std::fmt::Display for JobType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobType::InspectStatic => write!(f, "inspect_static"),
            JobType::Analyze => write!(f, "analyze"),
            JobType::Generate => write!(f, "generate"),
            JobType::Modify => write!(f, "modify"),
            JobType::Verify => write!(f, "verify"),
            JobType::Repair => write!(f, "repair"),
            JobType::Transform => write!(f, "transform"),
            JobType::Maintain => write!(f, "maintain"),
        }
    }
}

impl std::str::FromStr for JobType {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "inspect_static" => Ok(JobType::InspectStatic),
            "analyze" => Ok(JobType::Analyze),
            "generate" => Ok(JobType::Generate),
            "modify" => Ok(JobType::Modify),
            "verify" => Ok(JobType::Verify),
            "repair" => Ok(JobType::Repair),
            "transform" => Ok(JobType::Transform),
            "maintain" => Ok(JobType::Maintain),
            _ => Err(crate::error::Error::Validation(format!(
                "Unknown job type: {}",
                s
            ))),
        }
    }
}

// === Job Status ===

/// The current status of a job
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    /// Job is waiting to be processed
    Pending,
    /// Job is currently running
    Running,
    /// Job completed successfully
    Succeeded,
    /// Job failed
    Failed,
    /// Job was cancelled
    Cancelled,
}

impl std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobStatus::Pending => write!(f, "pending"),
            JobStatus::Running => write!(f, "running"),
            JobStatus::Succeeded => write!(f, "succeeded"),
            JobStatus::Failed => write!(f, "failed"),
            JobStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl JobStatus {
    /// Check if the job is in a terminal state
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            JobStatus::Succeeded | JobStatus::Failed | JobStatus::Cancelled
        )
    }

    /// Check if the job is still active
    pub fn is_active(&self) -> bool {
        matches!(self, JobStatus::Pending | JobStatus::Running)
    }
}

// === Task Types ===

/// The type of a task within a job
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum TaskType {
    /// Clone or open a repository
    RepositorySetup,
    /// Analyze codebase structure
    Analysis,
    /// Generate code
    CodeGeneration,
    /// Run tests
    Testing,
    /// Run static analysis
    StaticAnalysis,
    /// Build the project
    Build,
    /// Create a patch
    Patching,
    /// Review changes
    Review,
    /// Deploy
    Deploy,
}

impl std::fmt::Display for TaskType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskType::RepositorySetup => write!(f, "repository_setup"),
            TaskType::Analysis => write!(f, "analysis"),
            TaskType::CodeGeneration => write!(f, "code_generation"),
            TaskType::Testing => write!(f, "testing"),
            TaskType::StaticAnalysis => write!(f, "static_analysis"),
            TaskType::Build => write!(f, "build"),
            TaskType::Patching => write!(f, "patching"),
            TaskType::Review => write!(f, "review"),
            TaskType::Deploy => write!(f, "deploy"),
        }
    }
}

// === Job ===

/// A high-level operation submitted to Ghost Factory
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    /// Unique identifier
    pub id: JobId,
    /// The type of job
    pub job_type: JobType,
    /// Current status
    pub status: JobStatus,
    /// When the job was created
    pub created_at: DateTime<Utc>,
    /// When the job was last updated
    pub updated_at: DateTime<Utc>,
    /// Job-specific input (JSON value)
    pub input: serde_json::Value,
    /// Job result (if completed)
    pub result: Option<serde_json::Value>,
    /// Error message (if failed)
    pub error: Option<String>,
    /// Human-readable description
    pub description: Option<String>,
}

impl Job {
    /// Create a new job with the given type and input
    pub fn new(job_type: JobType, input: serde_json::Value) -> Self {
        let now = Utc::now();
        Self {
            id: JobId::new(),
            job_type,
            status: JobStatus::Pending,
            created_at: now,
            updated_at: now,
            input,
            result: None,
            error: None,
            description: None,
        }
    }

    /// Create a job with a description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Mark the job as running
    pub fn mark_running(&mut self) {
        self.status = JobStatus::Running;
        self.updated_at = Utc::now();
    }

    /// Mark the job as succeeded with a result
    pub fn mark_succeeded(&mut self, result: serde_json::Value) {
        self.status = JobStatus::Succeeded;
        self.result = Some(result);
        self.updated_at = Utc::now();
    }

    /// Mark the job as failed with an error
    pub fn mark_failed(&mut self, error: impl Into<String>) {
        self.status = JobStatus::Failed;
        self.error = Some(error.into());
        self.updated_at = Utc::now();
    }

    /// Mark the job as cancelled
    pub fn mark_cancelled(&mut self) {
        self.status = JobStatus::Cancelled;
        self.updated_at = Utc::now();
    }

    /// Cancel the job (if not already terminal)
    pub fn cancel(&mut self) -> bool {
        if self.status.is_terminal() {
            false
        } else {
            self.mark_cancelled();
            true
        }
    }
}

// === Task ===

/// A task within a job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    /// Unique identifier
    pub id: TaskId,
    /// The parent job ID
    pub job_id: JobId,
    /// The type of task
    pub task_type: TaskType,
    /// Current status
    pub status: JobStatus,
    /// Task IDs that must complete before this task
    pub dependencies: Vec<TaskId>,
    /// Task-specific input
    pub input: serde_json::Value,
    /// Task output
    pub output: Option<serde_json::Value>,
    /// When the task was created
    pub created_at: DateTime<Utc>,
    /// When the task was last updated
    pub updated_at: DateTime<Utc>,
}

impl Task {
    /// Create a new task
    pub fn new(job_id: JobId, task_type: TaskType, input: serde_json::Value) -> Self {
        let now = Utc::now();
        Self {
            id: TaskId::new(),
            job_id,
            task_type,
            status: JobStatus::Pending,
            dependencies: Vec::new(),
            input,
            output: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Add a dependency
    pub fn depends_on(mut self, task_id: TaskId) -> Self {
        self.dependencies.push(task_id);
        self
    }

    /// Mark the task as running
    pub fn mark_running(&mut self) {
        self.status = JobStatus::Running;
        self.updated_at = Utc::now();
    }

    /// Mark the task as succeeded
    pub fn mark_succeeded(&mut self, output: serde_json::Value) {
        self.status = JobStatus::Succeeded;
        self.output = Some(output);
        self.updated_at = Utc::now();
    }

    /// Mark the task as failed
    pub fn mark_failed(&mut self) {
        self.status = JobStatus::Failed;
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_new_has_correct_initial_state() {
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        assert_eq!(job.job_type, JobType::Analyze);
        assert_eq!(job.status, JobStatus::Pending);
        assert!(job.result.is_none());
        assert!(job.error.is_none());
    }

    #[test]
    fn job_status_transitions() {
        let mut job = Job::new(JobType::Verify, serde_json::json!({}));
        assert_eq!(job.status, JobStatus::Pending);

        job.mark_running();
        assert_eq!(job.status, JobStatus::Running);

        job.mark_succeeded(serde_json::json!({"ok": true}));
        assert_eq!(job.status, JobStatus::Succeeded);
        assert!(job.result.is_some());
    }

    #[test]
    fn job_cancel_works() {
        let mut job = Job::new(JobType::Repair, serde_json::json!({}));
        assert!(job.cancel());
        assert_eq!(job.status, JobStatus::Cancelled);
    }

    #[test]
    fn job_cancel_fails_when_terminal() {
        let mut job = Job::new(JobType::Transform, serde_json::json!({}));
        job.mark_succeeded(serde_json::json!({}));
        assert!(!job.cancel());
    }

    #[test]
    fn job_status_is_terminal() {
        assert!(!JobStatus::Pending.is_terminal());
        assert!(!JobStatus::Running.is_terminal());
        assert!(JobStatus::Succeeded.is_terminal());
        assert!(JobStatus::Failed.is_terminal());
        assert!(JobStatus::Cancelled.is_terminal());
    }

    #[test]
    fn job_type_display() {
        assert_eq!(JobType::Analyze.to_string(), "analyze");
        assert_eq!(JobType::Generate.to_string(), "generate");
    }

    #[test]
    fn job_type_from_str() {
        assert_eq!("analyze".parse::<JobType>().unwrap(), JobType::Analyze);
        assert_eq!("verify".parse::<JobType>().unwrap(), JobType::Verify);
        assert!("unknown".parse::<JobType>().is_err());
    }

    #[test]
    fn task_new_has_correct_initial_state() {
        let job_id = JobId::new();
        let task = Task::new(job_id, TaskType::Build, serde_json::json!({}));
        assert_eq!(task.job_id, job_id);
        assert_eq!(task.task_type, TaskType::Build);
        assert_eq!(task.status, JobStatus::Pending);
        assert!(task.dependencies.is_empty());
    }

    #[test]
    fn task_dependencies() {
        let job_id = JobId::new();
        let dep1 = TaskId::new();
        let dep2 = TaskId::new();
        let task = Task::new(job_id, TaskType::Testing, serde_json::json!({}))
            .depends_on(dep1)
            .depends_on(dep2);
        assert_eq!(task.dependencies.len(), 2);
        assert!(task.dependencies.contains(&dep1));
        assert!(task.dependencies.contains(&dep2));
    }
}
