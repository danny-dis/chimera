use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use ghost_api::{create_router, AppState};
use ghost_core::ids::JobId;
use ghost_runtime::{FileJobStore, InMemoryEventBus, LocalProcessExecutor, LocalWorkspaceManager};
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::test]
async fn oversized_record_is_refused_before_deserializing_full_input_or_result() {
    let root = tempfile::tempdir().unwrap();
    let jobs = root.path().join("jobs");
    std::fs::create_dir(&jobs).unwrap();
    let id = JobId::new();
    // Sparse malformed data must hit resource admission, not JSON parsing.
    std::fs::File::create(jobs.join(format!("{id}.json")))
        .unwrap()
        .set_len(4 * 1024 * 1024 + 1)
        .unwrap();
    let state = AppState::new(
        Arc::new(LocalWorkspaceManager::new(root.path().join("ws"))),
        Arc::new(LocalProcessExecutor::new()),
        Arc::new(InMemoryEventBus::new(16)),
        Arc::new(FileJobStore::new(&jobs)),
    );
    let app = create_router(state);
    for uri in [
        "/api/v1/console/jobs".to_owned(),
        format!("/api/v1/console/jobs/{id}"),
    ] {
        let response = app
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::SERVICE_UNAVAILABLE,
            "oversize must be refused before parsing"
        );
    }
}
