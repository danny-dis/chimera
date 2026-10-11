// lib.rs - Ghost Runtime

pub mod event_bus;
pub mod process;
pub mod runtime;
pub mod store;
pub mod workspace;
pub mod worker;

pub use event_bus::InMemoryEventBus;
pub use process::LocalProcessExecutor;
pub use runtime::Runtime;
pub use store::FileJobStore;
pub use worker::{CustomRuntime, KillReason, KillSwitch, NoopRuntime, SpawnHandle, SupervisedOutcome, Supervisor, WorkerRuntime};
pub use workspace::LocalWorkspaceManager;
