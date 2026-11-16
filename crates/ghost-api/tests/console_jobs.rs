use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use ghost_api::{create_router, AppState};
use ghost_core::{
    ids::JobId,
    job::{Job, JobType},
};
use ghost_runtime::{FileJobStore, InMemoryEventBus, LocalProcessExecutor, LocalWorkspaceManager};
use serde_json::{json, Value};
use std::{collections::HashSet, sync::Arc};
use tower::ServiceExt;

fn state(dir: &std::path::Path) -> AppState {
    AppState::new(
        Arc::new(LocalWorkspaceManager::new(dir.join("ws"))),
        Arc::new(LocalProcessExecutor::new()),
        Arc::new(InMemoryEventBus::new(16)),
        Arc::new(FileJobStore::new(dir.join("jobs"))),
    )
}
async fn get(app: &Router, uri: &str, token: Option<&str>) -> (StatusCode, Value) {
    let mut req = Request::builder().uri(uri);
    if let Some(token) = token {
        req = req.header("authorization", token);
    }
    let response = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}
fn job(n: u32, day: u32) -> Job {
    let mut value =
        serde_json::to_value(Job::new(JobType::Analyze, json!({"private":"input"}))).unwrap();
    value["id"] = json!(format!("00000000-0000-4000-8000-{n:012}"));
    value["created_at"] = json!(format!("2026-10-{day:02}T00:00:00Z"));
    value["updated_at"] = value["created_at"].clone();
    serde_json::from_value(value).unwrap()
}
fn ids(page: &Value) -> Vec<String> {
    page["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| j["id"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn default_and_maximum_page_sizes_and_each_exact_status_filter_are_honored() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    for n in 1..=101 {
        state.job_store.create(&job(n, 19)).await.unwrap();
    }
    let mut boundary = job(102, 19);
    boundary.description = Some("x".repeat(512));
    boundary.error = Some("x".repeat(8192));
    state.job_store.create(&boundary).await.unwrap();
    let statuses = [
        ghost_core::job::JobStatus::Running,
        ghost_core::job::JobStatus::Succeeded,
        ghost_core::job::JobStatus::Failed,
        ghost_core::job::JobStatus::Cancelled,
    ];
    for (index, status) in statuses.iter().enumerate() {
        let mut stored = job(200 + index as u32, 19);
        stored.status = *status;
        state.job_store.create(&stored).await.unwrap();
    }
    let app = create_router(state);
    for (query, count) in [("", 50), ("?limit=100", 100), ("?limit=1", 1)] {
        let (status, page) = get(&app, &format!("/api/v1/console/jobs{query}"), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(page["jobs"].as_array().unwrap().len(), count);
        assert!(page["next_cursor"].is_string());
    }
    for status in ["pending", "running", "succeeded", "failed", "cancelled"] {
        let (http, page) = get(&app, &format!("/api/v1/console/jobs?status={status}"), None).await;
        assert_eq!(http, StatusCode::OK);
        assert!(page["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|j| j["status"] == status));
        assert_eq!(
            page["jobs"].as_array().unwrap().len(),
            if status == "pending" { 50 } else { 1 }
        );
    }
    let (_, detail) = get(&app, &format!("/api/v1/console/jobs/{}", boundary.id), None).await;
    assert_eq!(detail["description_truncated"], false);
    assert_eq!(detail["error_truncated"], false);
}

#[tokio::test]
async fn stable_keyset_pages_are_bounded_tied_by_id_and_never_repeat_frozen_ids() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    for n in 1..=7 {
        state
            .job_store
            .create(&job(n, if n < 4 { 18 } else { 19 }))
            .await
            .unwrap();
    }
    let app = create_router(state);
    let mut cursor = None;
    let mut collected = Vec::new();
    loop {
        let uri = format!(
            "/api/v1/console/jobs?limit=2{}",
            cursor
                .as_ref()
                .map(|s| format!("&cursor={s}"))
                .unwrap_or_default()
        );
        let (status, page) = get(&app, &uri, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(page["consistency"], "live");
        assert!(page["jobs"].as_array().unwrap().len() <= 2);
        collected.extend(ids(&page));
        cursor = page["next_cursor"].as_str().map(str::to_owned);
        if cursor.is_none() {
            break;
        }
        assert!(collected.len() < 10, "pagination must terminate");
    }
    let expected: Vec<_> = (1..=7).rev().map(|n| job(n, 18).id.to_string()).collect();
    assert_eq!(collected, expected);
    assert_eq!(collected.iter().collect::<HashSet<_>>().len(), 7);
}

#[tokio::test]
async fn detail_and_summary_bound_unicode_without_leaking_raw_input_or_result() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    let mut stored = job(1, 19);
    stored.description = Some("🦀".repeat(513));
    stored.error = Some("é".repeat(8193));
    stored.result = Some(json!({"path":"C:/private/result"}));
    state.job_store.create(&stored).await.unwrap();
    let app = create_router(state);
    let (status, page) = get(&app, "/api/v1/console/jobs", None).await;
    assert_eq!(status, StatusCode::OK);
    let summary = &page["jobs"][0];
    assert_eq!(
        summary["description"].as_str().unwrap().chars().count(),
        512
    );
    assert_eq!(summary["description_truncated"], true);
    assert_eq!(
        summary
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<HashSet<_>>(),
        HashSet::from([
            "id",
            "type",
            "status",
            "created_at",
            "updated_at",
            "description",
            "description_truncated"
        ])
    );
    assert!(summary.get("result").is_none());
    assert!(summary.get("input").is_none());
    let (status, detail) = get(&app, &format!("/api/v1/console/jobs/{}", stored.id), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["error"].as_str().unwrap().chars().count(), 8192);
    assert_eq!(detail["error_truncated"], true);
    assert_eq!(detail["result_available"], true);
    assert_eq!(
        detail
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<HashSet<_>>(),
        HashSet::from([
            "id",
            "type",
            "status",
            "created_at",
            "updated_at",
            "description",
            "description_truncated",
            "error",
            "error_truncated",
            "result_available"
        ])
    );
    assert!(detail.get("result").is_none());
    assert!(detail.get("input").is_none());
    let (_, legacy) = get(&app, &format!("/api/v1/jobs/{}", stored.id), None).await;
    assert_eq!(legacy["description"], stored.description.unwrap());
    assert_eq!(legacy["result"], stored.result.unwrap());
    assert_eq!(legacy["error"], stored.error.unwrap());
    assert_eq!(legacy.as_object().unwrap().len(), 8);
}

#[tokio::test]
async fn new_routes_require_the_same_bearer_auth_even_for_invalid_queries_and_ids() {
    let dir = tempfile::tempdir().unwrap();
    let app = create_router(state(dir.path()).with_api_token("operator-secret").unwrap());
    for uri in [
        "/api/v1/capabilities",
        "/api/v1/console/jobs",
        "/api/v1/console/jobs?limit=bad",
        "/api/v1/console/jobs/bad-id",
        "/api/v1/console/openapi.json",
    ] {
        for token in [
            None,
            Some("Bearer wrong"),
            Some("Basic operator-secret"),
            Some("Bearer operator-secret extra"),
        ] {
            let (status, body) = get(&app, uri, token).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri} {token:?}");
            assert_eq!(body, json!({"error":"missing or invalid bearer token"}));
        }
    }
    for uri in [
        "/api/v1/capabilities",
        "/api/v1/console/jobs",
        "/api/v1/console/openapi.json",
    ] {
        assert_eq!(
            get(&app, uri, Some("Bearer operator-secret")).await.0,
            StatusCode::OK
        );
    }
}

#[tokio::test]
async fn rejects_invalid_unknown_duplicate_query_and_malformed_or_foreign_cursor() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    for n in 1..=3 {
        state.job_store.create(&job(n, 19)).await.unwrap();
    }
    let app = create_router(state);
    for suffix in [
        "limit=0",
        "limit=101",
        "limit=-1",
        "limit=bad",
        "limit=1&limit=2",
        "status=wat",
        "status=Pending",
        "unknown=1",
        "cursor=",
        "cursor=bogus",
        "cursor=%FF",
    ] {
        let (status, body) = get(&app, &format!("/api/v1/console/jobs?{suffix}"), None).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{suffix}");
        assert!(body["error"].is_string(), "{body}");
    }
    let (_, page) = get(&app, "/api/v1/console/jobs?limit=1&status=pending", None).await;
    let cursor = page["next_cursor"].as_str().unwrap();
    for status in ["running", "failed"] {
        assert_eq!(
            get(
                &app,
                &format!("/api/v1/console/jobs?status={status}&cursor={cursor}"),
                None
            )
            .await
            .0,
            StatusCode::BAD_REQUEST
        );
    }
    assert_eq!(
        get(&app, &format!("/api/v1/console/jobs?cursor={cursor}"), None)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        get(
            &app,
            &format!("/api/v1/console/jobs?cursor={}", "x".repeat(1025)),
            None
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn live_continuation_survives_anchor_deletion_and_excludes_newer_insertions() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    let store = state.job_store.clone();
    for n in 1..=4 {
        store.create(&job(n, 19)).await.unwrap();
    }
    let app = create_router(state);
    let (_, first) = get(&app, "/api/v1/console/jobs?limit=2", None).await;
    assert_eq!(
        ids(&first),
        vec![job(4, 19).id.to_string(), job(3, 19).id.to_string()]
    );
    let cursor = first["next_cursor"].as_str().unwrap();
    store.delete(job(3, 19).id).await.unwrap();
    store.create(&job(5, 20)).await.unwrap();
    let (status, second) = get(
        &app,
        &format!("/api/v1/console/jobs?limit=2&cursor={cursor}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        ids(&second),
        vec![job(2, 19).id.to_string(), job(1, 19).id.to_string()]
    );
    assert!(second["next_cursor"].is_null());
}

#[tokio::test]
async fn empty_null_detail_missing_malformed_and_generic_store_errors_are_honest() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    let store = state.job_store.clone();
    let app = create_router(state);
    let (status, page) = get(&app, "/api/v1/console/jobs", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        page,
        json!({"jobs":[],"next_cursor":null,"consistency":"live"})
    );
    let stored = job(1, 19);
    store.create(&stored).await.unwrap();
    let (status, detail) = get(&app, &format!("/api/v1/console/jobs/{}", stored.id), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(detail["description"].is_null());
    assert!(detail["error"].is_null());
    assert_eq!(detail["description_truncated"], false);
    assert_eq!(detail["error_truncated"], false);
    assert_eq!(detail["result_available"], false);
    assert_eq!(
        get(&app, "/api/v1/console/jobs/not-uuid", None).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        get(
            &app,
            &format!("/api/v1/console/jobs/{}", JobId::new()),
            None
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    std::fs::write(
        dir.path().join("jobs").join(format!("{}.json", stored.id)),
        b"corrupt-private-path",
    )
    .unwrap();
    for uri in [
        "/api/v1/console/jobs".to_owned(),
        format!("/api/v1/console/jobs/{}", stored.id),
    ] {
        let (status, body) = get(&app, &uri, None).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body, json!({"error":"job store unavailable"}));
    }
}
