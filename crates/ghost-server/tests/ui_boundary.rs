#[path = "../src/ui.rs"]
mod ui;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use tower::ServiceExt;

#[tokio::test]
async fn api_misses_are_json_not_spa_or_plain_text() {
    let root = std::env::temp_dir().join(format!(
        "ghost-ui-boundary-{}",
        ghost_core::ids::JobId::new()
    ));
    std::fs::create_dir_all(root.join("assets")).unwrap();
    std::fs::write(
        root.join("index.html"),
        "<!doctype html><title>Fixture</title>",
    )
    .unwrap();
    let assets = ui::UiAssets::load(&root, "127.0.0.1:3000".into()).unwrap();
    let app = ui::attach(Router::new(), assets);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/missing")
                .header("host", "127.0.0.1:3000")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/json"
    );
    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    assert_eq!(&body[..], br#"{"error":"not found"}"#);
}
