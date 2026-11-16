use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use ghost_api::{create_router, AppState};
use ghost_core::job::{Job, JobType};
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

async fn get(app: &Router, uri: &str, authorized: bool) -> (StatusCode, Value) {
    let mut req = Request::builder().uri(uri);
    if authorized {
        req = req.header("authorization", "Bearer secret");
    }
    let response = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[tokio::test]
async fn nulls_are_present_on_actual_wire_and_required_in_both_job_schemas() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    let job = Job::new(JobType::Analyze, json!({"not_public": true}));
    state.job_store.create(&job).await.unwrap();
    let app = create_router(state);
    let (_, detail) = get(&app, &format!("/api/v1/console/jobs/{}", job.id), false).await;
    assert!(detail.as_object().unwrap().contains_key("description"));
    assert!(detail.as_object().unwrap().contains_key("error"));
    assert!(detail["description"].is_null());
    assert!(detail["error"].is_null());
    let (_, page) = get(&app, "/api/v1/console/jobs", false).await;
    assert!(page.as_object().unwrap().contains_key("next_cursor"));
    assert!(page["next_cursor"].is_null());
    let (_, document) = get(&app, "/api/v1/console/openapi.json", false).await;
    let schemas = &document["components"]["schemas"];
    for (name, nullable) in [
        ("JobSummary", vec!["description"]),
        ("JobDetail", vec!["description", "error"]),
        ("JobsPage", vec!["next_cursor"]),
    ] {
        for field in nullable {
            assert!(
                schemas[name]["required"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(field)),
                "{name}.{field} must be required"
            );
            let property = &schemas[name]["properties"][field];
            assert!(
                property["type"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("null")),
                "{name}.{field} must allow explicit null"
            );
        }
    }
    assert_eq!(
        schemas["JobDetail"]["properties"]["error"]["maxLength"],
        8192
    );
    for (_, path) in document["paths"].as_object().unwrap() {
        let operation = &path["get"];
        assert_eq!(operation["security"], json!([{"bearer_auth": []}]));
        assert!(operation["responses"]["401"]["content"]["application/json"]["schema"].is_object());
    }
}

#[tokio::test]
async fn cursors_reject_noncanonical_json_unknown_fields_versions_and_scopes() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    for _ in 0..3 {
        state
            .job_store
            .create(&Job::new(JobType::Analyze, json!({})))
            .await
            .unwrap();
    }
    let app = create_router(state);
    let (_, first) = get(&app, "/api/v1/console/jobs?limit=1", false).await;
    let cursor = first["next_cursor"].as_str().unwrap();
    let bytes: Vec<u8> = cursor
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    let original: Value = serde_json::from_slice(&bytes).unwrap();
    let mut unknown = original.clone();
    unknown["unknown"] = json!(true);
    let mut version = original.clone();
    version["version"] = json!(2);
    let mut scope = original.clone();
    scope["scope"] = json!("other");
    let mut timestamp = original.clone();
    timestamp["created_at"] = json!("not-a-timestamp");
    let mut id = original.clone();
    id["id"] = json!("not-a-uuid");
    let mut bad = vec![
        cursor.to_uppercase(),
        format!("{cursor}0"),
        hex(format!(" {}", std::str::from_utf8(&bytes).unwrap()).as_bytes()),
    ];
    for value in [unknown, version, scope, timestamp, id] {
        bad.push(hex(&serde_json::to_vec(&value).unwrap()));
    }
    for cursor in bad {
        let (status, body) = get(
            &app,
            &format!("/api/v1/console/jobs?cursor={cursor}"),
            false,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body, json!({"error":"invalid jobs query"}));
    }
}

#[tokio::test]
async fn auth_precedes_even_percent_encoded_path_rejections_and_errors_stay_json() {
    let dir = tempfile::tempdir().unwrap();
    let app = create_router(state(dir.path()).with_api_token("secret").unwrap());
    for uri in [
        "/api/v1/console/jobs/%FF",
        "/api/v1/console/jobs?limit=1&status=failed&status=failed",
        "/api/v1/console/jobs?cursor=%FF",
    ] {
        assert_eq!(
            get(&app, uri, false).await,
            (
                StatusCode::UNAUTHORIZED,
                json!({"error":"missing or invalid bearer token"})
            )
        );
        let (status, body) = get(&app, uri, true).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"].is_string());
        assert_eq!(body.as_object().unwrap().len(), 1);
    }
}
