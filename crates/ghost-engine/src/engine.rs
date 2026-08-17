// engine.rs - Engine orchestration

use ghost_core::error::Result;
use ghost_core::job::{Job, JobStatus, JobType};
use tracing::{info, warn};

/// The Ghost Factory engine
#[derive(Debug)]
pub struct Engine {
    name: String,
}

impl Engine {
    /// Create a new engine
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
        }
    }

    /// Get the engine name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Plan a job — decompose into tasks
    pub fn plan(&self, job: &Job) -> Result<Vec<PlannedTask>> {
        info!(job_id = %job.id, "Planning job");

        // Initial planning logic — just one task per job for now
        let task = PlannedTask {
            task_type: TaskType::Analysis,
            description: format!("Execute job: {}", job.job_type),
            dependencies: vec![],
        };

        Ok(vec![task])
    }

    /// Execute a job
    pub async fn execute(&self, job: &mut Job) -> Result<()> {
        info!(job_id = %job.id, "Executing job");
        job.mark_running();

        // TODO: Actual execution logic
        // For now, mark as succeeded
        job.mark_succeeded(serde_json::json!({"status": "completed"}));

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskType {
    Analysis,
    Implementation,
    Testing,
    Review,
    Deployment,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_has_name() {
        let engine = Engine::new("test");
        assert_eq!(engine.name(), "test");
    }

    #[test]
    fn plan_returns_tasks() {
        let engine = Engine::new("test");
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        let tasks = engine.plan(&job).unwrap();
        assert!(!tasks.is_empty());
    }

    #[tokio::test]
    async fn execute_marks_job_succeeded() {
        let engine = Engine::new("test");
        let mut job = Job::new(JobType::Analyze, serde_json::json!({}));
        engine.execute(&mut job).await.unwrap();
        assert_eq!(job.status, JobStatus::Succeeded);
    }
}
