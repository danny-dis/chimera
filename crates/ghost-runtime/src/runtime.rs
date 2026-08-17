// runtime.rs - Runtime composition

use ghost_core::error::Result;
use ghost_core::event::Event;
use ghost_core::ports::{EventBus, Executor, WorkspaceManager};
use std::fmt;
use std::sync::Arc;
use tracing::info;

/// The Ghost Factory runtime
///
/// Composes the workspace manager, process executor, and event bus
/// into a single runtime that can execute jobs.
#[derive(Clone)]
pub struct Runtime {
    workspace_manager: Arc<dyn WorkspaceManager + Send + Sync>,
    executor: Arc<dyn Executor + Send + Sync>,
    event_bus: Arc<dyn EventBus + Send + Sync>,
}

impl fmt::Debug for Runtime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Runtime {{ workspace_manager: <dyn WorkspaceManager>, executor: <dyn Executor>, event_bus: <dyn EventBus> }}")
    }
}

impl Runtime {
    /// Create a new runtime with the given components
    pub fn new(
        workspace_manager: Arc<dyn WorkspaceManager + Send + Sync>,
        executor: Arc<dyn Executor + Send + Sync>,
        event_bus: Arc<dyn EventBus + Send + Sync>,
    ) -> Self {
        Self {
            workspace_manager,
            executor,
            event_bus,
        }
    }

    /// Get the workspace manager
    pub fn workspace_manager(&self) -> &Arc<dyn WorkspaceManager + Send + Sync> {
        &self.workspace_manager
    }

    /// Get the executor
    pub fn executor(&self) -> &Arc<dyn Executor + Send + Sync> {
        &self.executor
    }

    /// Get the event bus
    pub fn event_bus(&self) -> &Arc<dyn EventBus + Send + Sync> {
        &self.event_bus
    }

    /// Initialize the runtime
    pub async fn initialize(&self) -> Result<()> {
        info!("Initializing Ghost Factory runtime");

        self.event_bus
            .publish(Event::system(
                ghost_core::event::EventType::SystemStartup,
            ))
            .await?;

        info!("Ghost Factory runtime initialized");
        Ok(())
    }

    /// Shutdown the runtime
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down Ghost Factory runtime");

        self.event_bus
            .publish(Event::system(
                ghost_core::event::EventType::SystemShutdown,
            ))
            .await?;

        info!("Ghost Factory runtime shut down");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_bus::InMemoryEventBus;
    use crate::process::LocalProcessExecutor;
    use crate::workspace::LocalWorkspaceManager;
    use tempfile::tempdir;

    #[tokio::test]
    async fn runtime_composes_components() {
        let dir = tempdir().unwrap();
        let workspace_manager = Arc::new(LocalWorkspaceManager::new(dir.path()));
        let executor = Arc::new(LocalProcessExecutor::new());
        let event_bus = Arc::new(InMemoryEventBus::new(10));

        let runtime = Runtime::new(workspace_manager, executor, event_bus);
        runtime.initialize().await.unwrap();
        runtime.shutdown().await.unwrap();
    }
}
