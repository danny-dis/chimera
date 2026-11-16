// lib.rs - Ghost Runtime

mod bounded_store;
pub mod event_bus;
pub mod process;
pub mod runtime;
pub mod store;
pub mod worker;
pub mod workspace;

pub use event_bus::InMemoryEventBus;
pub use process::LocalProcessExecutor;
pub use runtime::Runtime;
pub use store::FileJobStore;
pub use worker::{
    CustomRuntime, KillReason, KillSwitch, NoopRuntime, SpawnHandle, SupervisedOutcome, Supervisor,
    WorkerRuntime,
};
pub use workspace::LocalWorkspaceManager;
