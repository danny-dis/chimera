// adapter.rs — Worker runtime adapter trait

use async_trait::async_trait;
use ghost_core::error::Result;
use ghost_core::worker::{RuntimeCaps, RuntimeId, WorkerRequest, WorkerResult};
use std::future::Future;
use std::pin::Pin;
use tokio::sync::oneshot;

/// A kill switch that can be sent to a running worker to request termination.
#[derive(Debug)]
pub struct KillSwitch {
    tx: oneshot::Sender<()>,
}

impl KillSwitch {
    /// Create a new kill switch pair (switch, receiver).
    pub fn new() -> (Self, oneshot::Receiver<()>) {
        let (tx, rx) = oneshot::channel();
        (Self { tx }, rx)
    }

    /// Signal the worker to terminate.
    pub fn kill(self) {
        let _ = self.tx.send(());
    }
}

impl Default for KillSwitch {
    fn default() -> Self {
        Self::new().0
    }
}

/// Handle returned by `spawn` that allows supervision of the running worker.
#[derive(Debug)]
pub struct SpawnHandle {
    /// Kill switch to terminate the worker.
    pub kill: KillSwitch,
    /// Optional: the worker's process ID for external monitoring.
    pub pid: Option<u32>,
}

/// Trait implemented by all worker runtime adapters.
#[async_trait]
pub trait WorkerRuntime: Send + Sync {
    /// Unique identifier for this runtime.
    fn id(&self) -> RuntimeId;

    /// Declared capabilities of this runtime.
    fn capabilities(&self) -> RuntimeCaps {
        RuntimeCaps::default()
    }

    /// Spawn a worker for the given request.
    ///
    /// Returns a tuple of (result future, spawn handle for supervision).
    /// The spawn handle allows the supervisor to kill the worker if needed.
    fn spawn(
        &self,
        req: WorkerRequest,
    ) -> (
        Pin<Box<dyn Future<Output = Result<WorkerResult>> + Send>>,
        SpawnHandle,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kill_switch_creation() {
        let (switch, _rx) = KillSwitch::new();
        switch.kill();
    }
}
