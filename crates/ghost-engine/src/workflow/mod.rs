//! Durable, serial dependency execution using the canonical verified slice runner.
mod candidate;
mod contract;
mod execute;
mod journal;

pub use contract::{frontier, Node, Plan};
pub use execute::{abort, execute, step, RunOptions};
pub use journal::{NodeState, WorkflowState};
