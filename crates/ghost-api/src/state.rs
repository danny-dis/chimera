// state.rs - Application state

use ghost_core::ports::{EventBus, Executor, WorkspaceManager};
use std::fmt;
use std::sync::Arc;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub workspace_manager: Arc<dyn WorkspaceManager + Send + Sync>,
    pub executor: Arc<dyn Executor + Send + Sync>,
    pub event_bus: Arc<dyn EventBus + Send + Sync>,
}

impl fmt::Debug for AppState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AppState {{ workspace_manager: <dyn WorkspaceManager>, executor: <dyn Executor>, event_bus: <dyn EventBus> }}")
    }
}

impl AppState {
    /// Create new application state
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
}
