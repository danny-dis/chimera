//! Durable dependency execution using the canonical verified slice runner.
pub mod app_contract;
mod batch;
mod candidate;
mod completion_policy;
mod contract;
mod execute;
pub mod final_budget;
mod final_limits;
mod integrate;
mod journal;
mod limited_worker;
mod provenance;
mod publication_capture;
mod publication_controller;
mod publication_ledger;
mod publication_prepare;
mod publication_protocol;
mod publication_receipt;

pub use completion_policy::{InputPin, PublicationPolicy};
pub use contract::{frontier, Node, Plan};
pub use execute::{abort, execute, execute_with_limit, step, step_with_limit, RunOptions};
pub use final_limits::FinalCorrectionLimits;
pub use journal::{NodeState, WorkflowState};
