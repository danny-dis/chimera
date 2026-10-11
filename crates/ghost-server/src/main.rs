// src/main.rs - Ghost Server

use anyhow::Result;
use ghost_api::{create_router, AppState};
use ghost_core::ports::{EventBus, Executor, JobStore, WorkspaceManager};
use ghost_runtime::{
    FileJobStore, InMemoryEventBus, LocalProcessExecutor, LocalWorkspaceManager,
};
use std::sync::Arc;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    info!("Starting Ghost Factory server");

    // Load configuration
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3000);
    let workspace_root = std::env::var("WORKSPACE_ROOT").unwrap_or_else(|_| "./workspaces".to_string());
    // Durable job store. Defaults to ./.ghost/jobs so records outlive the process.
    let job_store_root = std::env::var("JOB_STORE_ROOT").unwrap_or_else(|_| "./.ghost/jobs".to_string());

    // Create components
    let workspace_manager: Arc<dyn WorkspaceManager> = Arc::new(LocalWorkspaceManager::new(workspace_root));
    let executor: Arc<dyn Executor> = Arc::new(LocalProcessExecutor::new());
    let event_bus: Arc<dyn EventBus> = Arc::new(InMemoryEventBus::new(1000));
    let job_store: Arc<dyn JobStore> = Arc::new(FileJobStore::new(&job_store_root));

    info!(job_store = %job_store_root, "Job store ready");

    // Create application state
    let state = AppState::new(workspace_manager, executor, event_bus, job_store);

    // Create router
    let app = create_router(state);

    // Start server
    let addr = format!("{}:{}", host, port);
    info!("Ghost Factory server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
