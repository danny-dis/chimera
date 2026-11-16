use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use ghost_api::{create_router, AppState};
use ghost_runtime::{FileJobStore, InMemoryEventBus, LocalProcessExecutor, LocalWorkspaceManager};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

fn state(dir: &std::path::Path) -> AppState {
    AppState::new(
        Arc::new(LocalWorkspaceManager::new(dir.join("ws"))),
        Arc::new(LocalProcessExecutor::new()),
        Arc::new(InMemoryEventBus::new(16)),
        Arc::new(FileJobStore::new(dir.join("jobs"))),
    )
}

async fn get(app: &Router, uri: &str, auth: Option<&str>) -> (StatusCode, Value) {
    let mut request = Request::builder().uri(uri);
    if let Some(auth) = auth {
        request = request.header("authorization", auth);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, body)
}

#[tokio::test]
async fn capabilities_report_attached_execution_not_just_config_and_do_not_expose_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = state(dir.path());
    let config = ghost_api::SchedulerConfig {
        enabled: true,
        max_concurrent: 2,
        max_queued: 9,
        ..Default::default()
    };
    state.scheduler_config = config.clone();
    let disabled = create_router(state.clone());
    assert_eq!(
        get(&disabled, "/api/v1/capabilities", None).await.1["execution"]["enabled"],
        false
    );
    let scheduler = ghost_api::Scheduler::new(
        state.job_store.clone(),
        state.workspace_manager.clone(),
        state.event_bus.clone(),
        config,
    );
    let app = create_router(
        state
            .with_scheduler(scheduler)
            .unwrap()
            .with_api_token("secret-not-in-response")
            .unwrap(),
    );
    let (status, body) = get(
        &app,
        "/api/v1/capabilities",
        Some("Bearer secret-not-in-response"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["execution"],
        json!({"enabled":true,"max_concurrent":2,"max_queued":9})
    );
    assert!(!body.to_string().contains("secret-not-in-response"));
    assert!(!body
        .to_string()
        .contains(&dir.path().to_string_lossy().to_string()));
}

#[tokio::test]
async fn openapi_is_versioned_deterministic_and_matches_required_nullable_wire_shapes() {
    let dir = tempfile::tempdir().unwrap();
    let app = create_router(state(dir.path()));
    let (status, document) = get(&app, "/api/v1/console/openapi.json", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(document["openapi"], "3.1.0");
    assert_eq!(document["info"]["version"], "1");
    assert_eq!(
        document,
        get(&app, "/api/v1/console/openapi.json", None).await.1
    );
    let schemas = &document["components"]["schemas"];
    for name in [
        "Capabilities",
        "JobSummary",
        "JobDetail",
        "JobsPage",
        "JobStatus",
    ] {
        assert!(schemas.get(name).is_some(), "missing schema {name}");
    }
    let required = schemas["JobSummary"]["required"].as_array().unwrap();
    assert!(required.contains(&json!("description")));
    assert_eq!(
        schemas["JobSummary"]["properties"]["description"]["maxLength"],
        512
    );
    assert!(schemas["JobsPage"]["required"]
        .as_array()
        .unwrap()
        .contains(&json!("next_cursor")));
    assert_eq!(
        document["components"]["securitySchemes"]["bearer_auth"]["scheme"],
        "bearer"
    );
    for path in [
        "/api/v1/capabilities",
        "/api/v1/console/jobs",
        "/api/v1/console/jobs/{id}",
        "/api/v1/console/openapi.json",
    ] {
        assert!(
            document["paths"][path]["get"].is_object(),
            "missing operation {path}"
        );
    }
    assert!(
        document["paths"].get("/api/v1/jobs").is_none(),
        "legacy API is not silently changed/documented as console"
    );
}

#[tokio::test]
async fn capabilities_report_actual_disabled_execution_and_read_only_features() {
    let dir = tempfile::tempdir().unwrap();
    let app = create_router(state(dir.path()));
    let (status, body) = get(&app, "/api/v1/capabilities", None).await;
    assert_eq!(status, StatusCode::OK, "new capability endpoint must exist");
    assert_eq!(body["schema_version"], 1);
    assert_eq!(body["service"], "ghost-factory");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["console_mode"], "read_only");
    assert_eq!(body["execution"]["enabled"], false);
    assert!(body["execution"]["max_concurrent"].is_number());
    assert!(body["execution"]["max_queued"].is_number());
    assert_eq!(
        body["features"],
        json!({"jobs":true,"job_details":true,"workflows":false,"history":false,"artifacts":false,"research":false,"inspection":false,"submit":false,"cancel":false})
    );
    assert_eq!(body.as_object().unwrap().len(), 6);
}
