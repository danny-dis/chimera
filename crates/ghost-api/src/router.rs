// router.rs - HTTP router

use crate::handlers;
use crate::state::AppState;
use axum::{
    routing::{get, post},
    Router,
};

/// Create the application router
pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route(
            "/api/v1/jobs",
            post(handlers::create_job).get(handlers::list_jobs),
        )
        .route("/api/v1/jobs/:id", get(handlers::get_job))
        .route("/api/v1/jobs/:id/cancel", post(handlers::cancel_job))
        .with_state(state)
}
