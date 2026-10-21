// handlers/jobs.rs
//
// Jobs are persisted through the JobStore port. Nothing here reports success
// for work that did not happen: a job is created as Pending, and the response
// reflects what the store actually holds.
//
// With a scheduler attached (`AppState::with_scheduler`), creation validates
// the trusted-local execution contract BEFORE durable dispatch (400 on
// unsupported runtimes / malformed config, 429 when the bounded queue is
// full), and cancellation propagates to worker/verifier futures via the
// scheduler. All state transitions use `cas::compare_and_set` so a late
// completion can never overwrite Cancelled. Without a scheduler the legacy
// record-only behavior is preserved (jobs stay Pending).

use crate::state::AppState;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use ghost_core::ids::JobId;
use ghost_core::job::{Job, JobType};
use serde_json::{json, Value};

/// Map a core error onto an HTTP status + JSON body.
fn error_response(err: ghost_core::error::Error) -> (StatusCode, Json<Value>) {
    let status = if err.is_not_found() {
        StatusCode::NOT_FOUND
    } else if err.is_validation() {
        StatusCode::BAD_REQUEST
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    };
    (status, Json(json!({ "error": err.to_string() })))
}

fn job_to_json(job: &Job) -> Value {
    json!({
        "id": job.id.to_string(),
        "type": job.job_type.to_string(),
        "status": job.status.to_string(),
        "created_at": job.created_at.to_rfc3339(),
        "updated_at": job.updated_at.to_rfc3339(),
        "description": job.description,
        "result": job.result,
        "error": job.error,
    })
}

/// Enforce bearer auth when the server configured a token (remote binds).
/// Returns Some(401 response) when rejected, None when allowed. The token
/// value is never logged.
fn auth_rejection(state: &AppState, headers: &HeaderMap) -> Option<Response> {
    let expected = state.api_token.as_deref()?;
    let presented = crate::scheduler_config::extract_bearer(headers);
    let ok = presented
        .as_deref()
        .map(|p| crate::scheduler_config::bearer_valid(Some(p), expected))
        .unwrap_or(false);
    if ok {
        None
    } else {
        Some(
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "missing or invalid bearer token" })),
            )
                .into_response(),
        )
    }
}

/// Create a new job
pub async fn create_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    if let Some(rejection) = auth_rejection(&state, &headers) {
        return rejection;
    }
    if !body.is_object()
        || body.get("type").is_some_and(|v| !v.is_string())
        || body.get("input").is_some_and(|v| !v.is_object())
        || body
            .get("description")
            .is_some_and(|v| !v.is_string() && !v.is_null())
    {
        return error_response(ghost_core::error::Error::Validation(
            "job body must be an object with string type/description and object input".into(),
        ))
        .into_response();
    }
    let job_type_str = body
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("analyze");

    let job_type = match job_type_str.parse::<JobType>() {
        Ok(jt) => jt,
        Err(e) => {
            return error_response(e).into_response();
        }
    };

    let input = body.get("input").cloned().unwrap_or_else(|| json!({}));
    if job_type == JobType::InspectStatic && !state.scheduler_enabled() {
        return error_response(ghost_core::error::Error::Validation("static inspection requires an operational configured scheduler".into())).into_response();
    }
    let _admission = state.admission_lock.lock().await;
    match state.job_store.list().await {
        Ok(jobs)
            if jobs.iter().filter(|job| job.status.is_active()).count()
                >= state.scheduler_config.max_queued =>
        {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({"error": "job admission limit reached"})),
            )
                .into_response();
        }
        Err(error) => return error_response(error).into_response(),
        _ => {}
    }

    // Trusted-local admission: validate BEFORE durable dispatch when a
    // scheduler is attached. Unsupported runtimes and malformed config are
    // rejected with 400 and create no record.
    if state.scheduler_enabled() {
        if let Err(e) = state.scheduler.as_ref().expect("enabled scheduler").validate_admission(job_type, &input) {
            return error_response(e).into_response();
        }
    }

    let mut job = Job::new(job_type, input);
    if let Some(desc) = body.get("description").and_then(|v| v.as_str()) {
        job = job.with_description(desc);
    }

    // Persist BEFORE any side effects, so the store is the source of truth.
    if let Err(e) = state.job_store.create(&job).await {
        return error_response(e).into_response();
    }

    // Create the workspace for the job (non-fatal if it fails: the record
    // still exists and the job stays Pending for a retry).
    if job_type != JobType::InspectStatic {
        if let Err(e) = state.workspace_manager.create(job.id).await {
            tracing::warn!(job_id = %job.id, error = %e, "Workspace creation failed");
        }
    }

    let _ = state
        .event_bus
        .publish(ghost_core::event::Event::for_job(
            ghost_core::event::EventType::JobCreated,
            job.id,
        ))
        .await;

    // The scheduler background loop claims Pending jobs fairly; no direct
    // spawn here (prevents duplicated claims).
    (StatusCode::CREATED, Json(job_to_json(&job))).into_response()
}

/// Get a job by ID
pub async fn get_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Some(rejection) = auth_rejection(&state, &headers) {
        return rejection;
    }
    let job_id: JobId = match id.parse() {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": format!("Invalid job id '{}': {}", id, e) })),
            )
                .into_response();
        }
    };

    match state.job_store.get(job_id).await {
        Ok(job) => (StatusCode::OK, Json(job_to_json(&job))).into_response(),
        Err(e) => error_response(e).into_response(),
    }
}

/// List all jobs, newest first
pub async fn list_jobs(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    if let Some(rejection) = auth_rejection(&state, &headers) {
        return rejection;
    }
    match state.job_store.list().await {
        Ok(jobs) => {
            let items: Vec<Value> = jobs.iter().map(job_to_json).collect();
            (StatusCode::OK, Json(json!({ "jobs": items }))).into_response()
        }
        Err(e) => error_response(e).into_response(),
    }
}

/// Cancel a job. Cancellation of running jobs reaches worker/verifier futures
/// through the scheduler; after cancellation no late completion overwrites
/// Cancelled (all transitions use CAS).
pub async fn cancel_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Some(rejection) = auth_rejection(&state, &headers) {
        return rejection;
    }
    let job_id: JobId = match id.parse() {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": format!("Invalid job id '{}': {}", id, e) })),
            )
                .into_response();
        }
    };

    // Scheduler path: signal worker futures first, then CAS to Cancelled.
    if let Some(scheduler) = state.scheduler.clone() {
        match scheduler.request_cancel(job_id).await {
            Ok(true) => match state.job_store.get(job_id).await {
                Ok(job) => return (StatusCode::OK, Json(job_to_json(&job))).into_response(),
                Err(e) => return error_response(e).into_response(),
            },
            Ok(false) => {
                // Already terminal — report honestly with current status.
                return match state.job_store.get(job_id).await {
                    Ok(job) => (
                        StatusCode::CONFLICT,
                        Json(json!({
                            "error": format!("Job {} is already {}", job_id, job.status),
                            "id": job_id.to_string(),
                            "status": job.status.to_string(),
                        })),
                    )
                        .into_response(),
                    Err(e) => error_response(e).into_response(),
                };
            }
            Err(e) => return error_response(e).into_response(),
        }
    }

    // Legacy path (no scheduler): still CAS-guarded, no blind overwrite.
    let job = match state.job_store.get(job_id).await {
        Ok(j) => j,
        Err(e) => return error_response(e).into_response(),
    };

    if !job.status.is_active() {
        // Already terminal — report that honestly rather than pretending.
        return (
            StatusCode::CONFLICT,
            Json(json!({
                "error": format!("Job {} is already {}", job_id, job.status),
                "id": job_id.to_string(),
                "status": job.status.to_string(),
            })),
        )
            .into_response();
    }

    let mut replacement = job.clone();
    replacement.mark_cancelled();
    match crate::cas::compare_and_set(&state.job_store, &job, &replacement).await {
        Ok(true) => {}
        Ok(false) => {
            // Lost a race (e.g. finalized concurrently): report current truth.
            return match state.job_store.get(job_id).await {
                Ok(current) => (
                    StatusCode::CONFLICT,
                    Json(json!({
                        "error": format!("Job {} is already {}", job_id, current.status),
                        "id": job_id.to_string(),
                        "status": current.status.to_string(),
                    })),
                )
                    .into_response(),
                Err(e) => error_response(e).into_response(),
            };
        }
        Err(e) => return error_response(e).into_response(),
    }

    let _ = state
        .event_bus
        .publish(ghost_core::event::Event::for_job(
            ghost_core::event::EventType::JobCancelled,
            job_id,
        ))
        .await;

    match state.job_store.get(job_id).await {
        Ok(job) => (StatusCode::OK, Json(job_to_json(&job))).into_response(),
        Err(e) => error_response(e).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::create_router;
    use axum::body::Body;
    use axum::http::Request;
    use ghost_core::ports::JobStore;
    use ghost_runtime::{
        FileJobStore, InMemoryEventBus, LocalProcessExecutor, LocalWorkspaceManager,
    };
    use std::sync::Arc;
    use tower::ServiceExt;

    fn test_state(dir: &std::path::Path) -> AppState {
        AppState::new(
            Arc::new(LocalWorkspaceManager::new(dir.join("ws"))),
            Arc::new(LocalProcessExecutor::new()),
            Arc::new(InMemoryEventBus::new(16)),
            Arc::new(FileJobStore::new(dir.join("jobs"))),
        )
    }

    async fn body_json(resp: axum::response::Response) -> Value {
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn post(uri: &str, body: Value) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    fn post_authed(uri: &str, body: Value, token: &str) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {}", token))
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    fn get(uri: &str) -> Request<Body> {
        Request::builder().uri(uri).body(Body::empty()).unwrap()
    }

    #[tokio::test]
    async fn rejects_non_object_and_wrong_typed_job_fields() {
        let dir = tempfile::tempdir().unwrap();
        let state = test_state(dir.path());
        let store = state.job_store.clone();
        let app = create_router(state);
        for body in [
            json!(123),
            json!([]),
            json!({"type": 42}),
            json!({"input": []}),
            json!({"description": 123}),
        ] {
            let response = app
                .clone()
                .oneshot(post("/api/v1/jobs", body))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        }
        assert!(store.list().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn concurrent_admission_cannot_exceed_configured_queue_cap() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = test_state(dir.path());
        state.scheduler_config.max_queued = 2;
        let store = state.job_store.clone();
        let app = create_router(state);
        let mut requests = Vec::new();
        for _ in 0..8 {
            let router = app.clone();
            requests.push(tokio::spawn(async move {
                router
                    .oneshot(post("/api/v1/jobs", json!({"type": "analyze"})))
                    .await
                    .unwrap()
                    .status()
            }));
        }
        let mut created = 0;
        for request in requests {
            let status = request.await.unwrap();
            assert!(matches!(
                status,
                StatusCode::CREATED | StatusCode::TOO_MANY_REQUESTS
            ));
            created += usize::from(status == StatusCode::CREATED);
        }
        assert_eq!(created, 2);
        assert_eq!(store.list().await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn create_job_persists_and_returns_201() {
        let dir = tempfile::tempdir().unwrap();
        let app = create_router(test_state(dir.path()));

        let resp = app
            .oneshot(post(
                "/api/v1/jobs",
                json!({"type": "analyze", "description": "x"}),
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);

        let body = body_json(resp).await;
        let id = body["id"].as_str().unwrap().to_string();
        assert_eq!(body["type"], "analyze");
        assert_eq!(body["status"], "pending");
        assert_eq!(body["description"], "x");

        // The record must be on disk, not just in the response.
        let store = FileJobStore::new(dir.path().join("jobs"));
        let stored = store.get(id.parse().unwrap()).await.unwrap();
        assert_eq!(stored.status, ghost_core::job::JobStatus::Pending);
    }

    #[tokio::test]
    async fn get_job_returns_the_stored_record() {
        let dir = tempfile::tempdir().unwrap();
        let app = create_router(test_state(dir.path()));

        let created = app
            .clone()
            .oneshot(post("/api/v1/jobs", json!({"type": "verify"})))
            .await
            .unwrap();
        let id = body_json(created).await["id"].as_str().unwrap().to_string();

        let resp = app
            .oneshot(get(&format!("/api/v1/jobs/{}", id)))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = body_json(resp).await;
        assert_eq!(body["id"], id);
        assert_eq!(body["type"], "verify");
    }

    #[tokio::test]
    async fn get_unknown_job_returns_404() {
        let dir = tempfile::tempdir().unwrap();
        let app = create_router(test_state(dir.path()));
        let resp = app
            .oneshot(get(&format!("/api/v1/jobs/{}", JobId::new())))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_malformed_id_returns_400() {
        let dir = tempfile::tempdir().unwrap();
        let app = create_router(test_state(dir.path()));
        let resp = app.oneshot(get("/api/v1/jobs/not-a-uuid")).await.unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn unknown_job_type_returns_400() {
        let dir = tempfile::tempdir().unwrap();
        let app = create_router(test_state(dir.path()));
        let resp = app
            .oneshot(post("/api/v1/jobs", json!({"type": "nonsense"})))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn cancel_job_persists_cancelled_status() {
        let dir = tempfile::tempdir().unwrap();
        let app = create_router(test_state(dir.path()));

        let created = app
            .clone()
            .oneshot(post("/api/v1/jobs", json!({"type": "generate"})))
            .await
            .unwrap();
        let id = body_json(created).await["id"].as_str().unwrap().to_string();

        let resp = app
            .clone()
            .oneshot(post(&format!("/api/v1/jobs/{}/cancel", id), json!({})))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(body_json(resp).await["status"], "cancelled");

        // And it stayed cancelled across a re-read.
        let resp = app
            .oneshot(get(&format!("/api/v1/jobs/{}", id)))
            .await
            .unwrap();
        assert_eq!(body_json(resp).await["status"], "cancelled");
    }

    #[tokio::test]
    async fn cancelling_terminal_job_returns_409() {
        let dir = tempfile::tempdir().unwrap();
        let app = create_router(test_state(dir.path()));

        let created = app
            .clone()
            .oneshot(post("/api/v1/jobs", json!({"type": "repair"})))
            .await
            .unwrap();
        let id = body_json(created).await["id"].as_str().unwrap().to_string();

        // Cancel once (ok), then again (conflict).
        app.clone()
            .oneshot(post(&format!("/api/v1/jobs/{}/cancel", id), json!({})))
            .await
            .unwrap();
        let resp = app
            .oneshot(post(&format!("/api/v1/jobs/{}/cancel", id), json!({})))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn list_jobs_returns_created_jobs() {
        let dir = tempfile::tempdir().unwrap();
        let app = create_router(test_state(dir.path()));

        for t in ["analyze", "verify"] {
            app.clone()
                .oneshot(post("/api/v1/jobs", json!({"type": t})))
                .await
                .unwrap();
        }

        let resp = app.oneshot(get("/api/v1/jobs")).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = body_json(resp).await;
        assert_eq!(body["jobs"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn bearer_protected_when_token_configured() {
        let dir = tempfile::tempdir().unwrap();
        let state = test_state(dir.path()).with_api_token("secret-123").unwrap();
        let app = create_router(state);

        // No token -> 401.
        let resp = app
            .clone()
            .oneshot(post("/api/v1/jobs", json!({"type": "analyze"})))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // Wrong token -> 401.
        let resp = app
            .clone()
            .oneshot(post_authed(
                "/api/v1/jobs",
                json!({"type": "analyze"}),
                "wrong",
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // Correct token -> through to handler (201, scheduler disabled so no input validation).
        let resp = app
            .oneshot(post_authed(
                "/api/v1/jobs",
                json!({"type": "analyze"}),
                "secret-123",
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
    }
}
