// client.rs — HTTP client for the Ghost Factory server.
//
// Every CLI command that talks to the server goes through here, so the CLI
// reports what the server actually returned — never a placeholder.

use ghost_core::error::{Error, Result};
use serde_json::Value;
use std::time::Duration;

/// Default server address, matching ghost-server's default bind.
pub const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:3000";

/// Default connect/total timeout used by [`ApiClient::new`].
#[cfg(test)]
const DEFAULT_TIMEOUT_SECONDS: u64 = 30;

/// Hard cap on any buffered HTTP response body (64 KiB).
const MAX_RESPONSE_BYTES: usize = 64 * 1024;

/// The only job statuses the server is allowed to report.
const VALID_JOB_STATUSES: [&str; 5] = ["pending", "running", "succeeded", "failed", "cancelled"];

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
#[derive(Clone)]
pub struct ApiClient {
    base_url: String,
    http: reqwest::Client,
}

impl std::fmt::Debug for ApiClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApiClient")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl ApiClient {
    /// Build a client with library defaults: 30s timeout, no auth token,
    /// redirects disabled.
    #[cfg(test)]
    pub fn new(base_url: impl Into<String>) -> Self {
        Self::with_options(base_url, None, Duration::from_secs(DEFAULT_TIMEOUT_SECONDS))
            .expect("default ApiClient options (30s timeout, no token) are always valid")
    }

    /// Build a client with an explicit base URL, optional bearer token, and a
    /// connect/total timeout. Zero timeouts are rejected; redirects are never
    /// followed.
    pub fn with_options(
        base_url: impl Into<String>,
        token: Option<String>,
        timeout: Duration,
    ) -> Result<Self> {
        if timeout.is_zero() {
            return Err(Error::Provider(
                "HTTP timeout must be greater than zero".to_string(),
            ));
        }

        let base_url = base_url.into();
        let url = reqwest::Url::parse(&base_url)
            .map_err(|_| Error::Provider("Invalid server URL".into()))?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(Error::Provider(
                "Server URL must be HTTP(S) without credentials, query or fragment".into(),
            ));
        }
        let host = url.host_str().unwrap_or_default();
        let loopback = host == "localhost"
            || host
                .trim_matches(['[', ']'])
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback());
        if token.is_some() && url.scheme() != "https" && !loopback {
            return Err(Error::Provider(
                "Bearer authentication requires HTTPS outside loopback".into(),
            ));
        }
        let mut headers = reqwest::header::HeaderMap::new();
        if let Some(token) = token {
            let mut value = reqwest::header::HeaderValue::from_str(&format!("Bearer {}", token))
                .map_err(|_| Error::Provider("Invalid authorization token".into()))?;
            value.set_sensitive(true);
            headers.insert(reqwest::header::AUTHORIZATION, value);
        }

        let http = reqwest::Client::builder()
            .connect_timeout(timeout)
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .default_headers(headers)
            .build()
            .map_err(|e| Error::Provider(format!("Failed to build HTTP client: {}", e)))?;

        Ok(Self {
            base_url: url.as_str().trim_end_matches('/').to_string(),
            http,
        })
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

    /// Parse a response: 2xx must be a strict JSON object at most 64 KiB
    /// (read via a bounded chunk loop — never an unbounded `text()`); anything
    /// else becomes an error carrying the server's own message.
    async fn parse(resp: reqwest::Response) -> Result<Value> {
        let status = resp.status();
        let mut resp = resp;
        let mut body: Vec<u8> = Vec::new();
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| Error::Provider(format!("Failed to read response body: {}", e)))?
        {
            if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
                return Err(Error::Provider(format!(
                    "Response body exceeds the {} KiB limit",
                    MAX_RESPONSE_BYTES / 1024
                )));
            }
            body.extend_from_slice(&chunk);
        }

        let parsed = serde_json::from_slice::<Value>(&body);

        if status.is_success() {
            match parsed {
                Ok(value) if value.is_object() => Ok(value),
                Ok(_) => Err(Error::Provider(format!(
                    "Server returned {} but the response JSON was not an object",
                    status
                ))),
                Err(e) => Err(Error::Provider(format!(
                    "Server returned {} but the response body was not valid JSON: {}",
                    status, e
                ))),
            }
        } else {
            let msg = match parsed {
                Ok(value) => value
                    .get("error")
                    .and_then(|e| e.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| String::from_utf8_lossy(&body).into_owned()),
                Err(_) => String::from_utf8_lossy(&body).into_owned(),
            };
            Err(Error::Provider(format!(
                "Server returned {}: {}",
                status, msg
            )))
        }
    }

    /// A single job payload must echo the requested id and carry a known
    /// status.
    fn validate_job(requested_id: &str, value: Value) -> Result<Value> {
        let returned_id = value.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            Error::Provider(format!(
                "Server response for job {} was missing a string `id` field",
                requested_id
            ))
        })?;
        if returned_id != requested_id {
            return Err(Error::Provider(format!(
                "Server returned job id `{}` when `{}` was requested",
                returned_id, requested_id
            )));
        }
        let status = value
            .get("status")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                Error::Provider(format!(
                    "Server response for job {} was missing a string `status` field",
                    requested_id
                ))
            })?;
        if !VALID_JOB_STATUSES.contains(&status) {
            return Err(Error::Provider(format!(
                "Server returned job {} with unknown status `{}` (expected one of {:?})",
                requested_id, status, VALID_JOB_STATUSES
            )));
        }
        Ok(value)
    }

    /// The list endpoint must return a `jobs` array.
    fn validate_job_list(value: Value) -> Result<Value> {
        if value.get("jobs").and_then(|v| v.as_array()).is_none() {
            return Err(Error::Provider(
                "Server response for list jobs was missing a `jobs` array".to_string(),
            ));
        }
        Ok(value)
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

    /// POST /api/v1/jobs with an empty `input` object (compatibility shim
    /// over [`ApiClient::create_job_with_input`]).
    pub async fn create_job(&self, job_type: &str, description: Option<&str>) -> Result<Value> {
        self.create_job_with_input(job_type, description, Value::Object(serde_json::Map::new()))
            .await
    }

    /// POST /api/v1/jobs with a caller-supplied `input` payload.
    pub async fn create_job_with_input(
        &self,
        job_type: &str,
        description: Option<&str>,
        input: serde_json::Value,
    ) -> Result<Value> {
        let mut body = serde_json::json!({ "type": job_type, "input": input });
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
        let value = Self::parse(resp).await?;
        Self::validate_job(id, value)
    }

    /// GET /api/v1/jobs
    pub async fn list_jobs(&self) -> Result<Value> {
        let resp = self
            .http
            .get(format!("{}/api/v1/jobs", self.base_url))
            .send()
            .await
            .map_err(|e| self.transport_error(e))?;
        let value = Self::parse(resp).await?;
        Self::validate_job_list(value)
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
        let value = Self::parse(resp).await?;
        Self::validate_job(id, value)
    }
}

#[cfg(test)]
#[path = "client_security_tests.rs"]
mod security_tests;

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "client_test_support.rs"]
mod test_support;
