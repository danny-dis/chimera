use crate::{
    auth::auth_rejection,
    dto::{Capabilities, ConsoleFeatures, ConsoleMode, ErrorResponse, ExecutionCapabilities},
    AppState,
};
use axum::{
    extract::{Request, State},
    response::{IntoResponse, Response},
    Json,
};

/// Report read-only console features and actual attached execution configuration.
#[utoipa::path(
    get,
    path = "/api/v1/capabilities",
    operation_id = "getCapabilities",
    responses(
        (status = 200, description = "Read-only console capabilities", body = Capabilities),
        (status = 401, description = "Missing or invalid bearer token", body = ErrorResponse)
    ),
    security(("bearer_auth" = []))
)]
pub async fn capabilities(State(state): State<AppState>, request: Request) -> Response {
    if let Some(rejection) = auth_rejection(&state, request.headers()) {
        return rejection;
    }
    // AppState fields are public; use the attached scheduler's own immutable
    // bounds rather than trusting a separately mutated copy when attached.
    let config = state
        .scheduler
        .as_ref()
        .map(|scheduler| scheduler.config())
        .unwrap_or(&state.scheduler_config);
    Json(Capabilities {
        schema_version: 1,
        service: "ghost-factory".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        console_mode: ConsoleMode::ReadOnly,
        execution: ExecutionCapabilities {
            enabled: state.scheduler_enabled(),
            max_concurrent: config.max_concurrent,
            max_queued: config.max_queued,
        },
        features: ConsoleFeatures {
            jobs: true,
            job_details: true,
            workflows: false,
            history: false,
            artifacts: false,
            research: false,
            inspection: false,
            submit: false,
            cancel: false,
        },
    })
    .into_response()
}
