// client.rs — HTTP client for the Ghost Factory server.
//
// Every CLI command that talks to the server goes through here, so the CLI
// reports what the server actually returned — never a placeholder.

use ghost_core::error::{Error, Result};
use serde_json::Value;

/// Default server address, matching ghost-server's default bind.
pub const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:3000";

/// Resolve the server base URL: explicit flag > GHOST_SERVER_URL env > default.
pub fn resolve_base_url(explicit: Option<&str>) -> String {
    if let Some(url) = explicit {
        return url.trim_end_matches('/').to_string();
    }
    if let Ok(url) = std::env::var("GHOST_SERVER_URL") {
        if !url.trim().is_empty() {
            return url.trim_end_matches('/').to_string();
        }
    }
    DEFAULT_SERVER_URL.to_string()
}

/// Thin JSON client over the Ghost Factory REST API.
#[derive(Debug, Clone)]
pub struct ApiClient {
    base_url: String,
    http: reqwest::Client,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: reqwest::Client::new(),
        }
    }

    #[allow(dead_code)]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Turn a transport failure into an actionable error naming the server.
    fn transport_error(&self, e: reqwest::Error) -> Error {
        if e.is_connect() {
            Error::Provider(format!(
                "Cannot reach Ghost Factory server at {} — is it running? (ghost-server)",
                self.base_url
            ))
        } else {
            Error::Provider(format!("Request to {} failed: {}", self.base_url, e))
        }
    }

    /// Parse a response: 2xx returns the JSON body, anything else becomes an
    /// error carrying the server's own message.
    async fn parse(resp: reqwest::Response) -> Result<Value> {
        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| Error::Provider(format!("Failed to read response body: {}", e)))?;

        let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::String(text.clone()));

        if status.is_success() {
            Ok(parsed)
        } else {
            let msg = parsed
                .get("error")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| text.clone());
            Err(Error::Provider(format!("Server returned {}: {}", status, msg)))
        }
    }

    /// GET /health
    pub async fn health(&self) -> Result<Value> {
        let resp = self
            .http
            .get(format!("{}/health", self.base_url))
            .send()
            .await
            .map_err(|e| self.transport_error(e))?;
        Self::parse(resp).await
    }

    /// POST /api/v1/jobs
    pub async fn create_job(&self, job_type: &str, description: Option<&str>) -> Result<Value> {
        let mut body = serde_json::json!({ "type": job_type });
        if let Some(d) = description {
            body["description"] = Value::String(d.to_string());
        }
        let resp = self
            .http
            .post(format!("{}/api/v1/jobs", self.base_url))
            .json(&body)
            .send()
            .await
            .map_err(|e| self.transport_error(e))?;
        Self::parse(resp).await
    }

    /// GET /api/v1/jobs/:id
    pub async fn get_job(&self, id: &str) -> Result<Value> {
        let resp = self
            .http
            .get(format!("{}/api/v1/jobs/{}", self.base_url, id))
            .send()
            .await
            .map_err(|e| self.transport_error(e))?;
        Self::parse(resp).await
    }

    /// GET /api/v1/jobs
    pub async fn list_jobs(&self) -> Result<Value> {
        let resp = self
            .http
            .get(format!("{}/api/v1/jobs", self.base_url))
            .send()
            .await
            .map_err(|e| self.transport_error(e))?;
        Self::parse(resp).await
    }

    /// POST /api/v1/jobs/:id/cancel
    pub async fn cancel_job(&self, id: &str) -> Result<Value> {
        let resp = self
            .http
            .post(format!("{}/api/v1/jobs/{}/cancel", self.base_url, id))
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|e| self.transport_error(e))?;
        Self::parse(resp).await
    }
}

#[cfg(test)]
mod tests {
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
}
