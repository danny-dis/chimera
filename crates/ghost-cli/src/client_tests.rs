use super::test_support::Fixture;
use super::*;

#[test]
fn explicit_url_wins_and_trailing_slash_is_stripped() {
    std::env::set_var("GHOST_SERVER_URL", "http://env-host:9999");
    assert_eq!(
        resolve_base_url(Some("http://flag-host:1111/")),
        "http://flag-host:1111"
    );
    std::env::remove_var("GHOST_SERVER_URL");
}

#[test]
fn env_url_used_when_no_flag() {
    std::env::set_var("GHOST_SERVER_URL", "http://env-host:9999/");
    assert_eq!(resolve_base_url(None), "http://env-host:9999");
    std::env::remove_var("GHOST_SERVER_URL");
}

#[test]
fn default_url_when_nothing_set() {
    std::env::remove_var("GHOST_SERVER_URL");
    assert_eq!(resolve_base_url(None), DEFAULT_SERVER_URL);
}

#[test]
fn blank_env_falls_back_to_default() {
    std::env::set_var("GHOST_SERVER_URL", "   ");
    assert_eq!(resolve_base_url(None), DEFAULT_SERVER_URL);
    std::env::remove_var("GHOST_SERVER_URL");
}

#[test]
fn client_strips_trailing_slash() {
    let c = ApiClient::new("http://localhost:3000/");
    assert_eq!(c.base_url(), "http://localhost:3000");
}

// ------------------------------------------------------------------
// Options / validation unit checks
// ------------------------------------------------------------------

/// Extract a Provider message without needing Display/Debug on Error.
fn err_msg(e: Error) -> String {
    match e {
        Error::Provider(m) => m,
        _ => String::from("<non-provider error>"),
    }
}

#[test]
fn zero_timeout_is_rejected() {
    let err = ApiClient::with_options("http://localhost:3000", None, Duration::ZERO);
    assert!(err.is_err(), "zero timeout must be rejected");
    assert!(
        err_msg(err.unwrap_err()).contains("greater than zero"),
        "error must name the zero-timeout cause"
    );
}

#[test]
fn with_options_accepts_positive_timeout_and_strips_slash() {
    let c = ApiClient::with_options(
        "http://localhost:3000/",
        Some("tok".to_string()),
        Duration::from_secs(5),
    );
    assert!(c.is_ok(), "positive timeout must be accepted");
    assert_eq!(c.unwrap().base_url(), "http://localhost:3000");
}

// ------------------------------------------------------------------
// Local HTTP fixture regression tests
//
// These spin a one-shot TCP listener that speaks minimal HTTP/1.1. They
// pin down THIS client's response validation and headers — they are not
// a mock of the real Ghost Factory server and prove nothing about the
// actual server's behavior.
// ------------------------------------------------------------------

#[tokio::test]
async fn plain_text_2xx_errors_instead_of_becoming_a_string_value() {
    let f = Fixture::spawn("200 OK", "", "hello");
    let client = ApiClient::new(&f.base_url);
    let err = client
        .health()
        .await
        .expect_err("non-JSON 2xx body must be an error, not Value::String");
    assert!(
        err_msg(err).contains("not valid JSON"),
        "error must flag the invalid JSON body"
    );
}

#[tokio::test]
async fn non_object_2xx_json_is_rejected() {
    let f = Fixture::spawn("200 OK", "", "\"just a string\"");
    let client = ApiClient::new(&f.base_url);
    let err = client
        .health()
        .await
        .expect_err("non-object 2xx JSON must be an error");
    assert!(
        err_msg(err).contains("not an object"),
        "error must flag the non-object JSON"
    );
}

#[tokio::test]
async fn json_array_2xx_is_rejected() {
    let f = Fixture::spawn("200 OK", "", "[1,2,3]");
    let client = ApiClient::new(&f.base_url);
    let err = client
        .health()
        .await
        .expect_err("JSON array 2xx must be an error");
    assert!(
        err_msg(err).contains("not an object"),
        "error must flag the non-object JSON"
    );
}

#[tokio::test]
async fn response_body_larger_than_64_kib_is_rejected() {
    let pad = "a".repeat(64 * 1024);
    let body = format!("{{\"pad\":\"{}\"}}", pad); // strictly larger than 64 KiB
    let f = Fixture::spawn("200 OK", "", &body);
    let client = ApiClient::new(&f.base_url);
    let err = client
        .health()
        .await
        .expect_err("oversized body must be rejected by the bounded read");
    assert!(
        err_msg(err).contains("64 KiB"),
        "error must name the size limit"
    );
}

#[tokio::test]
async fn error_status_surfaces_server_error_field() {
    let f = Fixture::spawn("400 Bad Request", "", "{\"error\":\"bad job type\"}");
    let client = ApiClient::new(&f.base_url);
    let err = client.health().await.expect_err("4xx must be an error");
    let msg = err_msg(err);
    assert!(msg.contains("400"), "error must carry the status");
    assert!(
        msg.contains("bad job type"),
        "error must carry server message"
    );
}

#[tokio::test]
async fn redirects_are_not_followed() {
    let f = Fixture::spawn("302 Found", "location: /somewhere\r\n", "");
    let client = ApiClient::new(&f.base_url);
    let err = client
        .health()
        .await
        .expect_err("302 must surface as an error (redirects disabled)");
    assert!(err_msg(err).contains("302"), "error must carry the status");
}

#[tokio::test]
async fn bearer_token_is_sent_when_configured() {
    let f = Fixture::spawn("200 OK", "", "{\"status\":\"ok\"}");
    let client = ApiClient::with_options(
        &f.base_url,
        Some("secret-token".to_string()),
        Duration::from_secs(5),
    )
    .expect("with_options succeeds");
    let value = client.health().await.expect("health succeeds");
    assert_eq!(value["status"], "ok");
    let request = f.await_request().to_ascii_lowercase();
    assert!(
        request.contains("authorization: bearer secret-token"),
        "request must carry the bearer header; raw request:\n{}",
        request
    );
}

#[tokio::test]
async fn get_job_accepts_valid_id_and_status() {
    let f = Fixture::spawn("200 OK", "", "{\"id\":\"j1\",\"status\":\"running\"}");
    let client = ApiClient::new(&f.base_url);
    let value = client.get_job("j1").await.expect("valid job passes");
    assert_eq!(value["id"], "j1");
    assert_eq!(value["status"], "running");
}

#[tokio::test]
async fn get_job_rejects_mismatched_id() {
    let f = Fixture::spawn("200 OK", "", "{\"id\":\"other\",\"status\":\"running\"}");
    let client = ApiClient::new(&f.base_url);
    let err = client
        .get_job("wanted")
        .await
        .expect_err("id mismatch must fail");
    let msg = err_msg(err);
    assert!(msg.contains("other"), "error must name the returned id");
    assert!(msg.contains("wanted"), "error must name the requested id");
}

#[tokio::test]
async fn get_job_rejects_unknown_status() {
    let f = Fixture::spawn("200 OK", "", "{\"id\":\"j1\",\"status\":\"weird\"}");
    let client = ApiClient::new(&f.base_url);
    let err = client
        .get_job("j1")
        .await
        .expect_err("unknown status must fail");
    assert!(err_msg(err).contains("weird"), "error must name the status");
}

#[tokio::test]
async fn cancel_job_validates_id_and_status() {
    let f = Fixture::spawn("200 OK", "", "{\"id\":\"other\",\"status\":\"running\"}");
    let client = ApiClient::new(&f.base_url);
    let err = client
        .cancel_job("j1")
        .await
        .expect_err("cancel response id mismatch must fail");
    assert!(
        err_msg(err).contains("other"),
        "error must name the returned id"
    );
}

#[tokio::test]
async fn list_jobs_requires_jobs_array() {
    let f = Fixture::spawn("200 OK", "", "{\"items\":[]}");
    let client = ApiClient::new(&f.base_url);
    let err = client
        .list_jobs()
        .await
        .expect_err("missing jobs array must fail");
    assert!(
        err_msg(err).contains("jobs"),
        "error must mention jobs array"
    );
}

#[tokio::test]
async fn list_jobs_accepts_jobs_array() {
    let f = Fixture::spawn(
        "200 OK",
        "",
        "{\"jobs\":[{\"id\":\"j1\",\"status\":\"pending\"}]}",
    );
    let client = ApiClient::new(&f.base_url);
    let value = client.list_jobs().await.expect("jobs array passes");
    assert!(value["jobs"].is_array());
}

#[tokio::test]
async fn create_job_with_input_posts_input_and_description() {
    let f = Fixture::spawn("201 Created", "", "{\"id\":\"j9\",\"type\":\"build\"}");
    let client = ApiClient::new(&f.base_url);
    let value = client
        .create_job_with_input("build", Some("hi"), serde_json::json!({"key": "val"}))
        .await
        .expect("create with input succeeds");
    assert_eq!(value["id"], "j9");
    let request = f.await_request().to_ascii_lowercase();
    assert!(
        request.contains("post /api/v1/jobs"),
        "must be a POST; raw:\n{}",
        request
    );
    assert!(
        request.contains("\"input\":{\"key\":\"val\"}"),
        "request must carry the input payload; raw:\n{}",
        request
    );
    assert!(
        request.contains("\"description\":\"hi\""),
        "request must carry the description; raw:\n{}",
        request
    );
}

#[tokio::test]
async fn create_job_delegates_with_empty_input() {
    let f = Fixture::spawn("201 Created", "", "{\"id\":\"j10\",\"type\":\"build\"}");
    let client = ApiClient::new(&f.base_url);
    let value = client
        .create_job("build", None)
        .await
        .expect("compat create_job succeeds");
    assert_eq!(value["id"], "j10");
    let request = f.await_request().to_ascii_lowercase();
    assert!(
        request.contains("\"input\":{}"),
        "compat create_job must send empty input; raw:\n{}",
        request
    );
}
