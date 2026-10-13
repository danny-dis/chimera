// workflow.rs - Orchestration layer (YAML workflows, dependency resolution)

use serde::{Deserialize, Serialize};
use std::fmt;

/// A workflow definition — ordered tasks with dependencies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    /// Unique name
    pub name: String,
    /// Description
    pub description: Option<String>,
    /// Tasks in this workflow
    pub tasks: Vec<WorkflowTask>,
}

impl Workflow {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            tasks: Vec::new(),
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn add_task(mut self, task: WorkflowTask) -> Self {
        self.tasks.push(task);
        self
    }

    /// Get task execution order (topological sort by dependencies)
    pub fn execution_order(&self) -> Vec<usize> {
        // Simple topological sort
        let mut visited = vec![false; self.tasks.len()];
        let mut order = Vec::new();

        fn visit(idx: usize, tasks: &[WorkflowTask], visited: &mut [bool], order: &mut Vec<usize>) {
            if visited[idx] {
                return;
            }
            visited[idx] = true;
            for dep in &tasks[idx].depends_on {
                if let Some(dep_idx) = tasks.iter().position(|t| &t.id == dep) {
                    visit(dep_idx, tasks, visited, order);
                }
            }
            order.push(idx);
        }

        for i in 0..self.tasks.len() {
            visit(i, &self.tasks, &mut visited, &mut order);
        }
        order
    }
}

/// A task within a workflow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowTask {
    /// Unique task ID
    pub id: String,
    /// Task type
    pub task_type: String,
    /// Description
    pub description: Option<String>,
    /// Task IDs this depends on
    pub depends_on: Vec<String>,
    /// Maximum retries
    pub max_retries: u32,
    /// Timeout in seconds
    pub timeout_seconds: Option<u64>,
}

impl WorkflowTask {
    pub fn new(id: impl Into<String>, task_type: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            task_type: task_type.into(),
            description: None,
            depends_on: Vec::new(),
            max_retries: 0,
            timeout_seconds: None,
        }
    }

    pub fn depends_on(mut self, task_id: impl Into<String>) -> Self {
        self.depends_on.push(task_id.into());
        self
    }

    pub fn with_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    pub fn with_timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = Some(seconds);
        self
    }
}

/// Validation strategy (from StrongDM pattern)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationStrategy {
    /// Holdout testing — test on unseen data
    Holdout,
    /// Digital Twin Universe — simulate execution
    DigitalTwin,
    /// Mutation testing — inject faults and verify detection
    Mutation,
    /// External review — human or separate agent
    ExternalReview,
}

impl std::fmt::Display for ValidationStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationStrategy::Holdout => write!(f, "holdout"),
            ValidationStrategy::DigitalTwin => write!(f, "digital_twin"),
            ValidationStrategy::Mutation => write!(f, "mutation"),
            ValidationStrategy::ExternalReview => write!(f, "external_review"),
        }
    }
}

/// Validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Which strategy was used
    pub strategy: ValidationStrategy,
    /// Whether validation passed
    pub passed: bool,
    /// Findings (issues found)
    pub findings: Vec<String>,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
}

impl ValidationResult {
    pub fn passed(strategy: ValidationStrategy, confidence: f64) -> Self {
        Self {
            strategy,
            passed: true,
            findings: Vec::new(),
            confidence,
        }
    }

    pub fn failed(strategy: ValidationStrategy, findings: Vec<String>) -> Self {
        Self {
            strategy,
            passed: false,
            findings,
            confidence: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workflow_execution_order() {
        let workflow = Workflow::new("test")
            .add_task(WorkflowTask::new("a", "analyze"))
            .add_task(WorkflowTask::new("b", "generate").depends_on("a"))
            .add_task(WorkflowTask::new("c", "test").depends_on("b"));
        let order = workflow.execution_order();
        assert_eq!(order, vec![0, 1, 2]);
    }

    #[test]
    fn workflow_with_branch() {
        let workflow = Workflow::new("test")
            .add_task(WorkflowTask::new("a", "analyze"))
            .add_task(WorkflowTask::new("b1", "gen1").depends_on("a"))
            .add_task(WorkflowTask::new("b2", "gen2").depends_on("a"))
            .add_task(
                WorkflowTask::new("c", "combine")
                    .depends_on("b1")
                    .depends_on("b2"),
            );
        let order = workflow.execution_order();
        assert_eq!(order[0], 0); // a first
        assert_eq!(order[3], 3); // c last
    }

    #[test]
    fn task_builder() {
        let task = WorkflowTask::new("task1", "analyze")
            .depends_on("dep1")
            .with_retries(3)
            .with_timeout(60);
        assert_eq!(task.depends_on, vec!["dep1"]);
        assert_eq!(task.max_retries, 3);
        assert_eq!(task.timeout_seconds, Some(60));
    }
}
