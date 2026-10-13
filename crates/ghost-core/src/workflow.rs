// workflow.rs - Orchestration layer (YAML workflows, dependency resolution)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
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

/// Workflow definition validation failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowValidationError {
    /// A task ID contained only whitespace.
    BlankId { index: usize },
    /// Two tasks used the same exact ID.
    DuplicateId {
        id: String,
        first_index: usize,
        duplicate_index: usize,
    },
    /// A task refers to an ID that is not present in the workflow.
    MissingDependency { task_id: String, dependency: String },
    /// A dependency path leads back to a task already being visited.
    Cycle { task_ids: Vec<String> },
}

impl fmt::Display for WorkflowValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BlankId { index } => write!(f, "workflow task at index {index} has a blank ID"),
            Self::DuplicateId {
                id,
                first_index,
                duplicate_index,
            } => write!(
                f,
                "workflow task ID `{id}` is duplicated at indexes {first_index} and {duplicate_index}"
            ),
            Self::MissingDependency {
                task_id,
                dependency,
            } => write!(
                f,
                "workflow task `{task_id}` depends on missing task `{dependency}`"
            ),
            Self::Cycle { task_ids } => {
                write!(f, "workflow dependency cycle: {}", task_ids.join(" -> "))
            }
        }
    }
}

impl std::error::Error for WorkflowValidationError {}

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

    /// Validate IDs and dependencies without accepting a partial execution plan.
    pub fn validate(&self) -> Result<(), WorkflowValidationError> {
        self.checked_execution_order().map(|_| ())
    }

    /// Get a validated dependency-respecting execution order.
    pub fn checked_execution_order(&self) -> Result<Vec<usize>, WorkflowValidationError> {
        let mut task_indexes = HashMap::with_capacity(self.tasks.len());
        for (index, task) in self.tasks.iter().enumerate() {
            if task.id.trim().is_empty() {
                return Err(WorkflowValidationError::BlankId { index });
            }
            if let Some(first_index) = task_indexes.insert(task.id.as_str(), index) {
                return Err(WorkflowValidationError::DuplicateId {
                    id: task.id.clone(),
                    first_index,
                    duplicate_index: index,
                });
            }
        }

        for task in &self.tasks {
            for dependency in &task.depends_on {
                if !task_indexes.contains_key(dependency.as_str()) {
                    return Err(WorkflowValidationError::MissingDependency {
                        task_id: task.id.clone(),
                        dependency: dependency.clone(),
                    });
                }
            }
        }

        // 0 = unvisited, 1 = visiting, 2 = complete.
        let mut states = vec![0_u8; self.tasks.len()];
        let mut order = Vec::with_capacity(self.tasks.len());
        let mut stack = Vec::new();

        for root in 0..self.tasks.len() {
            if states[root] != 0 {
                continue;
            }

            states[root] = 1;
            stack.push((root, 0_usize));

            while let Some((task_index, dependency_index)) = stack.last_mut() {
                if *dependency_index == self.tasks[*task_index].depends_on.len() {
                    let completed_index = *task_index;
                    states[completed_index] = 2;
                    order.push(completed_index);
                    stack.pop();
                    continue;
                }

                let dependency = &self.tasks[*task_index].depends_on[*dependency_index];
                *dependency_index += 1;
                let dependency_task_index = task_indexes[dependency.as_str()];

                match states[dependency_task_index] {
                    0 => {
                        states[dependency_task_index] = 1;
                        stack.push((dependency_task_index, 0));
                    }
                    1 => {
                        let Some(cycle_start) = stack
                            .iter()
                            .position(|(index, _)| *index == dependency_task_index)
                        else {
                            return Err(WorkflowValidationError::Cycle {
                                task_ids: vec![self.tasks[dependency_task_index].id.clone()],
                            });
                        };
                        let mut task_ids = stack[cycle_start..]
                            .iter()
                            .map(|(index, _)| self.tasks[*index].id.clone())
                            .collect::<Vec<_>>();
                        task_ids.push(self.tasks[dependency_task_index].id.clone());
                        return Err(WorkflowValidationError::Cycle { task_ids });
                    }
                    _ => {}
                }
            }
        }

        Ok(order)
    }

    /// Get task execution order (topological sort by dependencies)
    pub fn execution_order(&self) -> Vec<usize> {
        self.checked_execution_order().unwrap_or_default()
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
