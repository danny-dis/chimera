// lib.rs - Ghost Core

pub mod config;
pub mod error;
pub mod event;
pub mod ids;
pub mod job;
pub mod ports;

// Re-exports for convenience
pub use config::Config;
pub use error::{Error, Result};
pub use event::{Event, EventType};
pub use ids::{EventId, JobId, RepositoryId, TaskId};
pub use job::{Job, JobStatus, JobType, Task, TaskType};
pub use ports::{EventBus, Executor, RepositoryProvider, WorkspaceManager};
