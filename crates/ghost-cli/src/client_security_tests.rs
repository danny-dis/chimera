use super::*;

#[test]
fn bearer_credentials_are_not_exposed_by_client_debug() {
    let credential = "fixture-client-private-credential";
    let client = ApiClient::with_options(
        DEFAULT_SERVER_URL,
        Some(credential.into()),
        Duration::from_secs(5),
    )
    .unwrap();
    assert!(
        !format!("{client:?}").contains(credential),
        "Debug exposed a bearer credential"
    );
}

#[test]
fn bearer_credentials_cannot_use_remote_plaintext_http() {
    let result = ApiClient::with_options(
        "http://example.invalid",
        Some("fixture-only".into()),
        Duration::from_secs(5),
    );
    assert!(
        result.is_err(),
        "bearer token could be transmitted without TLS"
    );
}

#[test]
fn endpoint_credentials_and_query_are_rejected_without_echoing_values() {
    for url in [
        "http://user:fixture-private@localhost:3000",
        "http://localhost:3000?token=fixture-private",
    ] {
        let result = ApiClient::with_options(url, None, Duration::from_secs(5));
        assert!(result.is_err(), "credential-bearing endpoint was accepted");
        assert!(!result.unwrap_err().to_string().contains("fixture-private"));
    }
}
