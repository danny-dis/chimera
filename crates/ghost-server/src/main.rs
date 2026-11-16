// src/main.rs - Ghost Server
//
// Secure defaults: loopback bind, explicit trusted-local acknowledgement for
// host execution, bearer-token requirement for remote binds. No token logging,
// no permissive CORS browser-execution layer.

mod authority;
mod ui;

use anyhow::{Context, Result};
use authority::SchedulerAuthority;
use ghost_api::{create_router, AppState, Scheduler, SchedulerConfig};
use ghost_core::ports::{EventBus, Executor, JobStore, WorkspaceManager};
use ghost_runtime::{FileJobStore, InMemoryEventBus, LocalProcessExecutor, LocalWorkspaceManager};
use std::sync::Arc;
use tracing::info;

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_usize(key: &str, default: usize) -> usize {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn trusted_local_acknowledged() -> bool {
    matches!(
        std::env::var("GHOST_ALLOW_TRUSTED_LOCAL")
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str(),
        "1" | "true" | "yes"
    )
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing (never log bearer tokens: no header/secret logging here).
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    info!("Starting Ghost Factory server");

    // Load configuration — default loopback.
    let host = env_or("HOST", "127.0.0.1");
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let workspace_root = env_or("WORKSPACE_ROOT", "./workspaces");
    // Durable job store. Defaults to ./.ghost/jobs so records outlive the process.
    let job_store_root = env_or("JOB_STORE_ROOT", "./.ghost/jobs");
    let runs_dir = env_or("GHOST_RUNS_DIR", "./.ghost/runs");
    let max_concurrent = env_usize("GHOST_MAX_CONCURRENT", 2);
    let max_queued = env_usize("GHOST_MAX_QUEUED", 16);
    let api_token = std::env::var("GHOST_API_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());

    let ui_dir = std::env::var_os("GHOST_UI_DIR").map(std::path::PathBuf::from);
    if ui_dir.is_some() {
        let numeric_loopback = host
            .trim_matches(['[', ']'])
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback());
        if !numeric_loopback || api_token.is_none() {
            anyhow::bail!("UI mode requires a numeric loopback bind and GHOST_API_TOKEN");
        }
    }

    // Secure-server rule: remote bind requires a configured bearer token.
    let loopback = ghost_api::scheduler_config::is_loopback_host(&host);
    if !loopback && api_token.is_none() {
        anyhow::bail!(
            "refusing remote bind on host '{}': set GHOST_API_TOKEN to a bearer token for non-loopback binds",
            host
        );
    }

    // Bind and capture the immutable UI before scheduler effects can begin.
    let addr = format!("{}:{}", host, port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    let ui_assets = ui_dir
        .as_ref()
        .map(|root| ui::UiAssets::load(root, listener.local_addr()?.to_string()))
        .transpose()?;

    // Create components
    let workspace_manager: Arc<dyn WorkspaceManager> =
        Arc::new(LocalWorkspaceManager::new(workspace_root));
    let executor: Arc<dyn Executor> = Arc::new(LocalProcessExecutor::new());
    let event_bus: Arc<dyn EventBus> = Arc::new(InMemoryEventBus::new(1000));
    let job_store: Arc<dyn JobStore> = Arc::new(FileJobStore::new(&job_store_root));

    info!(job_store = %job_store_root, "Job store ready");

    // Create application state (compatibility: `new` has no scheduler/token).
    let mut state = AppState::new(
        workspace_manager.clone(),
        executor,
        event_bus.clone(),
        job_store.clone(),
    );

    if let Some(token) = api_token {
        state = state
            .with_api_token(token)
            .context("invalid GHOST_API_TOKEN")?;
        info!("Bearer-token job protection enabled");
    }

    // Explicit scheduler enablement: host execution requires BOTH the server
    // flag AND per-job acknowledgement (enforced in input validation).
    let mut scheduler_handle: Option<Arc<Scheduler>> = None;
    let scheduler_enabled = trusted_local_acknowledged();
    let scheduler_authority = SchedulerAuthority::acquire(std::path::Path::new(&job_store_root))?;
    if scheduler_enabled {
        let cfg = SchedulerConfig::enabled_with_bounds(
            max_concurrent,
            max_queued,
            runs_dir.clone().into(),
        )
        .context("invalid scheduler bounds")?;
        let scheduler = Scheduler::new(job_store, workspace_manager, event_bus, cfg);
        // Restart reconciliation runs inside start(); orphaned Running ->
        // Failed/interrupted, Pending stays schedulable.
        scheduler
            .start()
            .await
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        info!(
            max_concurrent,
            max_queued,
            runs_dir = %runs_dir,
            "Trusted-local scheduler enabled (explicit acknowledgement)"
        );
        state = state
            .with_scheduler(Arc::clone(scheduler_handle.insert(scheduler)))
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    } else {
        info!("Scheduler disabled: set GHOST_ALLOW_TRUSTED_LOCAL=1 to enable host execution; jobs will remain Pending");
    }

    // Create router. No permissive CORS layer: browser job execution is not opened.
    let app = create_router(state);
    let app = match ui_assets {
        Some(assets) => ui::attach(app, assets),
        None => app,
    };

    // Start server
    info!(
        "Ghost Factory server listening on {}",
        listener.local_addr()?
    );
    let server = axum::serve(listener, app);
    // Graceful shutdown: Ctrl-C cancels/drains active scheduler attempts.
    let shutdown_scheduler = scheduler_handle.clone();
    server
        .with_graceful_shutdown(async move {
            let _ = tokio::signal::ctrl_c().await;
            info!("Shutdown signal received; draining scheduler");
            if let Some(s) = shutdown_scheduler {
                s.shutdown().await;
            }
        })
        .await?;

    drop(scheduler_authority);
    Ok(())
}
