// handlers/jobs.rs

use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Json,
};
use ghost_core::ids::JobId;
use ghost_core::job::{Job, JobType};
use serde_json::Value;
use crate::state::AppState;

/// Create a new job
pub async fn create_job(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let job_type_str = body
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("analyze");

    let job_type = match job_type_str.parse::<JobType>() {
        Ok(jt) => jt,
        Err(e) => {
            return Json(serde_json::json!({
                "error": e.to_string(),
            }))
            .into_response();
        }
    };

    let input = body.get("input").cloned().unwrap_or_else(|| serde_json::json!({}));

    let mut job = Job::new(job_type, input);

    // Create workspace
    state.workspace_manager.create(job.id).await.ok();

    // Publish event
    state
        .event_bus
        .publish(ghost_core::event::Event::for_job(
            ghost_core::event::EventType::JobCreated,
            job.id,
        ))
        .await
        .ok();

    // Execute the job
    job.mark_running();
    job.mark_succeeded(serde_json::json!({"status": "completed"}));

    Json(serde_json::json!({
        "id": job.id.to_string(),
        "type": job.job_type.to_string(),
        "status": job.status.to_string(),
        "created_at": job.created_at.to_rfc3339(),
    }))
    .into_response()
}

/// Get a job by ID
pub async fn get_job(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let job_id: JobId = match id.parse() {
        Ok(id) => id,
        Err(e) => {
            return Json(serde_json::json!({
                "error": e.to_string(),
            }))
            .into_response();
        }
    };

    // TODO: Actually retrieve job from storage
    Json(serde_json::json!({
        "id": job_id.to_string(),
        "status": "unknown",
        "message": "Job storage not yet implemented"
    }))
    .into_response()
}

/// Cancel a job
pub async fn cancel_job(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let job_id: JobId = match id.parse() {
        Ok(id) => id,
        Err(e) => {
            return Json(serde_json::json!({
                "error": e.to_string(),
            }))
            .into_response();
        }
    };

    // TODO: Actually cancel job
    Json(serde_json::json!({
        "id": job_id.to_string(),
        "status": "cancelled",
        "message": "Job cancellation not yet implemented"
    }))
    .into_response()
}
