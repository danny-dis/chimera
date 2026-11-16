//! Durable dependency execution using the canonical verified slice runner.
pub mod app_contract;
mod batch;
mod candidate;
mod contract;
mod execute;
pub mod final_budget;
mod final_limits;
mod integrate;
mod journal;
mod provenance;

pub use contract::{frontier, Node, Plan};
pub use execute::{abort, execute, execute_with_limit, step, step_with_limit, RunOptions};
pub use final_limits::FinalCorrectionLimits;
pub use journal::{NodeState, WorkflowState};
