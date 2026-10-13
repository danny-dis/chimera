// state.rs - Application state

use crate::scheduler::Scheduler;
use crate::scheduler_config::SchedulerConfig;
use ghost_core::ports::{EventBus, Executor, JobStore, WorkspaceManager};
use std::fmt;
use std::sync::Arc;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub workspace_manager: Arc<dyn WorkspaceManager + Send + Sync>,
    pub executor: Arc<dyn Executor + Send + Sync>,
    pub event_bus: Arc<dyn EventBus + Send + Sync>,
    /// Durable job storage. Jobs survive restarts; the API is not a
    /// stateless echo.
    pub job_store: Arc<dyn JobStore + Send + Sync>,
    pub(crate) admission_lock: Arc<tokio::sync::Mutex<()>>,
    /// Bounded trusted-local scheduler. `None` preserves the legacy
    /// behavior (jobs stay Pending; no host execution). Use
    /// `with_scheduler` to enable real execution explicitly.
    pub scheduler: Option<Arc<Scheduler>>,
    /// Scheduler bounds/admission configuration (used when `scheduler` is set).
    pub scheduler_config: SchedulerConfig,
    /// Bearer token for remote binds. `None` = loopback trusted-local mode
    /// (no token required). `Some` = job endpoints require
    /// `Authorization: Bearer <token>`. Never logged.
    pub api_token: Option<String>,
}

impl fmt::Debug for AppState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AppState {{ workspace_manager: <dyn WorkspaceManager>, executor: <dyn Executor>, event_bus: <dyn EventBus>, job_store: <dyn JobStore>, scheduler_enabled: {}, has_token: {} }}",
            self.scheduler.is_some(), self.api_token.is_some())
    }
}

impl AppState {
    /// Create new application state (compatibility preserved).
    ///
    /// The new state has NO scheduler (legacy: submitted jobs remain
    /// Pending) and NO auth token (loopback trusted-local mode). Use
    /// `with_scheduler` / `with_api_token` to enable execution and remote
    /// protection explicitly.
    pub fn new(
        workspace_manager: Arc<dyn WorkspaceManager + Send + Sync>,
        executor: Arc<dyn Executor + Send + Sync>,
        event_bus: Arc<dyn EventBus + Send + Sync>,
        job_store: Arc<dyn JobStore + Send + Sync>,
    ) -> Self {
        Self {
            workspace_manager,
            executor,
            event_bus,
            job_store,
            admission_lock: Arc::new(tokio::sync::Mutex::new(())),
            scheduler: None,
            scheduler_config: SchedulerConfig::default(),
            api_token: None,
        }
    }

    /// Explicit scheduler-enabled builder. The scheduler must already be
    /// constructed (with an enabled `SchedulerConfig`); this only attaches
    /// it. Returns an error if the config is invalid or not enabled, so a
    /// misconfigured server cannot silently execute host code.
    pub fn with_scheduler(mut self, scheduler: Arc<Scheduler>) -> ghost_core::error::Result<Self> {
        if !scheduler.is_enabled() {
            return Err(ghost_core::error::Error::Configuration(
                "refusing to attach a disabled scheduler; enable explicitly with trusted-local acknowledgement"
                    .into(),
            ));
        }
        self.scheduler_config = scheduler.config().clone();
        self.scheduler = Some(scheduler);
        Ok(self)
    }

    /// Attach a bearer token for remote binds. Empty tokens are rejected.
    pub fn with_api_token(mut self, token: impl Into<String>) -> ghost_core::error::Result<Self> {
        let token = token.into();
        if token.trim().is_empty() {
            return Err(ghost_core::error::Error::Configuration(
                "api token cannot be blank".into(),
            ));
        }
        self.api_token = Some(token);
        Ok(self)
    }

    /// True when real host execution is enabled.
    pub fn scheduler_enabled(&self) -> bool {
        self.scheduler
            .as_ref()
            .map(|s| s.is_enabled())
            .unwrap_or(false)
    }
}
