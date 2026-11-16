//! Console auth uses exactly the same bearer extraction/comparison as legacy jobs.
//! Keep this additive: legacy handler behavior remains untouched.

use crate::{dto::ErrorResponse, scheduler_config, AppState};
use axum::{
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

pub(crate) fn error_response(status: StatusCode, message: &str) -> Response {
    (
        status,
        Json(ErrorResponse {
            error: message.to_owned(),
        }),
    )
        .into_response()
}

pub(crate) fn auth_rejection(state: &AppState, headers: &HeaderMap) -> Option<Response> {
    let expected = state.api_token.as_deref()?;
    let presented = scheduler_config::extract_bearer(headers);
    if scheduler_config::bearer_valid(presented.as_deref(), expected) {
        None
    } else {
        Some(error_response(
            StatusCode::UNAUTHORIZED,
            "missing or invalid bearer token",
        ))
    }
}
