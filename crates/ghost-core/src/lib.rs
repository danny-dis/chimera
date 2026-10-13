// lib.rs - Ghost Core

pub mod acceptance;
pub mod config;
pub mod error;
pub mod evaluator;
pub mod event;
pub mod evolution;
pub mod governance;
pub mod ids;
pub mod job;
pub mod modes;
pub mod ports;
pub mod runlog;
pub mod spec;
pub mod worker;
pub mod workflow;

// Re-exports for convenience
pub use config::Config;
pub use error::{Error, Result};
pub use evaluator::CapabilityEvaluator;
pub use event::{Event, EventType};
pub use evolution::{
    decide_candidate, Candidate, CapabilityKind, Evaluation, EvolutionBudget, EvolutionDecision,
    ExperimentRecord, Metric, Objective, ObjectiveDirection,
};
pub use governance::{Budget, Gate, GateStatus, Role};
pub use ids::{EventId, JobId, RepositoryId, TaskId};
pub use job::{Job, JobStatus, JobType, Task, TaskType};
pub use modes::OperationalMode;
pub use ports::{EventBus, Executor, JobStore, RepositoryProvider, WorkspaceManager};
pub use spec::{GherkinScenario, NLSpec, PRD};
pub use workflow::{ValidationResult, ValidationStrategy, Workflow, WorkflowTask};
