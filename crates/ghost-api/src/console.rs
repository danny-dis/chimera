//! Additive authenticated read-only routes. See CONSOLE.md for live pagination.

use crate::{
    auth::{auth_rejection, error_response},
    capabilities,
    dto::{Consistency, ErrorResponse, JobDetail, JobStatus, JobSummary, JobsPage},
    AppState,
};
use axum::{
    extract::{FromRequestParts, Path, Query, Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Utc};
use ghost_core::ids::JobId;
use serde::{Deserialize, Serialize};
use utoipa::{Modify, OpenApi};

const CURSOR_SCOPE: &str = "console.jobs";
const MAX_CURSOR_LENGTH: usize = 1024;
const MAX_HISTORY_RECORDS: usize = 5000;
const MAX_HISTORY_BYTES: usize = 64 * 1024 * 1024;
const MAX_RECORD_BYTES: usize = 4 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JobsQuery {
    limit: Option<usize>,
    status: Option<JobStatus>,
    cursor: Option<String>,
}

// Struct field order plus typed timestamp/UUID/status serialization defines the
// canonical compact UTF-8 JSON. Re-encoding rejects alternate spellings, missing
// fields, duplicate fields, whitespace, key ordering and uppercase hexadecimal.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    version: u8,
    scope: String,
    status: Option<JobStatus>,
    created_at: DateTime<Utc>,
    id: JobId,
}

impl Cursor {
    fn encode(&self) -> String {
        // Every field has an infallible JSON representation (no floats/maps).
        let json = serde_json::to_vec(self).expect("console cursor is JSON serializable");
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut encoded = String::with_capacity(json.len() * 2);
        for byte in json {
            encoded.push(HEX[(byte >> 4) as usize] as char);
            encoded.push(HEX[(byte & 15) as usize] as char);
        }
        encoded
    }

    fn decode(encoded: &str, status: Option<JobStatus>) -> Result<Self, ()> {
        if encoded.is_empty() || encoded.len() > MAX_CURSOR_LENGTH || encoded.len() % 2 != 0 {
            return Err(());
        }
        let mut bytes = Vec::with_capacity(encoded.len() / 2);
        for pair in encoded.as_bytes().chunks_exact(2) {
            let digit = |byte| match byte {
                b'0'..=b'9' => Ok(byte - b'0'),
                b'a'..=b'f' => Ok(byte - b'a' + 10),
                _ => Err(()),
            };
            bytes.push((digit(pair[0])? << 4) | digit(pair[1])?);
        }
        let cursor: Self = serde_json::from_slice(&bytes).map_err(|_| ())?;
        if cursor.version != 1
            || cursor.scope != CURSOR_SCOPE
            || cursor.status != status
            || cursor.encode() != encoded
        {
            return Err(());
        }
        Ok(cursor)
    }
}

fn invalid_query() -> Response {
    error_response(StatusCode::BAD_REQUEST, "invalid jobs query")
}

/// List bounded job summaries in descending (created_at, id) order.
///
/// Continuations are live, not snapshots. Each admitted read still scans and sorts
/// the finite store. Record count, serialized bytes, directory work and concurrent
/// blocking reads are bounded before returning bounded page/text projections.
#[utoipa::path(
    get,
    path = "/api/v1/console/jobs",
    operation_id = "listConsoleJobs",
    params(
        ("limit" = Option<usize>, Query, minimum = 1, maximum = 100, description = "Page size (default 50)"),
        ("status" = Option<JobStatus>, Query, description = "Exact lowercase status filter"),
        ("cursor" = Option<String>, Query, max_length = 1024, description = "Opaque live continuation bound to the exact status filter")
    ),
    responses(
        (status = 200, description = "Bounded live page", body = JobsPage),
        (status = 400, description = "Invalid query or cursor", body = ErrorResponse),
        (status = 401, description = "Missing or invalid bearer token", body = ErrorResponse),
        (status = 500, description = "Job store unavailable", body = ErrorResponse),
        (status = 503, description = "Bounded history unavailable or resource budget exceeded", body = ErrorResponse)
    ),
    security(("bearer_auth" = []))
)]
pub async fn jobs(State(state): State<AppState>, request: Request) -> Response {
    if let Some(rejection) = auth_rejection(&state, request.headers()) {
        return rejection;
    }
    // Do not use Query as an argument extractor: auth must win over malformed
    // query syntax, with the same generic JSON envelope on every console route.
    let Query(query) = match Query::<JobsQuery>::try_from_uri(request.uri()) {
        Ok(query) => query,
        Err(_) => return invalid_query(),
    };
    let limit = query.limit.unwrap_or(50);
    if !(1..=100).contains(&limit) {
        return invalid_query();
    }
    let cursor = match query
        .cursor
        .as_deref()
        .map(|value| Cursor::decode(value, query.status))
        .transpose()
    {
        Ok(cursor) => cursor,
        Err(_) => return invalid_query(),
    };
    let mut jobs = match state
        .job_store
        .list_bounded(MAX_HISTORY_RECORDS, MAX_HISTORY_BYTES)
        .await
    {
        Ok(jobs) => jobs,
        Err(ghost_core::error::Error::Configuration(_)) => {
            return error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "bounded job history unavailable",
            )
        }
        Err(_) => {
            return error_response(StatusCode::INTERNAL_SERVER_ERROR, "job store unavailable")
        }
    };
    jobs.retain(|job| {
        query
            .status
            .is_none_or(|status| JobStatus::from(job.status) == status)
            && cursor.as_ref().is_none_or(|cursor| {
                (job.created_at, job.id.inner()) < (cursor.created_at, cursor.id.inner())
            })
    });
    jobs.sort_unstable_by(|left, right| {
        (right.created_at, right.id.inner()).cmp(&(left.created_at, left.id.inner()))
    });
    let has_more = jobs.len() > limit;
    jobs.truncate(limit);
    let next_cursor = if has_more {
        jobs.last().map(|job| {
            Cursor {
                version: 1,
                scope: CURSOR_SCOPE.to_owned(),
                status: query.status,
                created_at: job.created_at,
                id: job.id,
            }
            .encode()
        })
    } else {
        None
    };
    Json(JobsPage {
        jobs: jobs.iter().map(JobSummary::from).collect(),
        next_cursor,
        consistency: Consistency::Live,
    })
    .into_response()
}

/// Read bounded job metadata without returning input, result or artifact contents.
#[utoipa::path(
    get,
    path = "/api/v1/console/jobs/{id}",
    operation_id = "getConsoleJob",
    params(("id" = String, Path, format = Uuid, description = "Job UUID")),
    responses(
        (status = 200, description = "Bounded job metadata", body = JobDetail),
        (status = 400, description = "Invalid job ID", body = ErrorResponse),
        (status = 401, description = "Missing or invalid bearer token", body = ErrorResponse),
        (status = 404, description = "Job not found", body = ErrorResponse),
        (status = 500, description = "Job store unavailable", body = ErrorResponse),
        (status = 503, description = "Bounded history unavailable or resource budget exceeded", body = ErrorResponse)
    ),
    security(("bearer_auth" = []))
)]
pub async fn job(State(state): State<AppState>, request: Request) -> Response {
    if let Some(rejection) = auth_rejection(&state, request.headers()) {
        return rejection;
    }
    // Even percent-decoding/UTF-8 path rejections occur only after auth.
    let (mut parts, _) = request.into_parts();
    let Path(id) = match Path::<String>::from_request_parts(&mut parts, &state).await {
        Ok(path) => path,
        Err(_) => return error_response(StatusCode::BAD_REQUEST, "invalid job id"),
    };
    let id: JobId = match id.parse() {
        Ok(id) => id,
        Err(_) => return error_response(StatusCode::BAD_REQUEST, "invalid job id"),
    };
    match state.job_store.get_bounded(id, MAX_RECORD_BYTES).await {
        Ok(job) => Json(JobDetail::from(&job)).into_response(),
        Err(ghost_core::error::Error::Configuration(_)) => error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "bounded job history unavailable",
        ),
        Err(error) if error.is_not_found() => {
            error_response(StatusCode::NOT_FOUND, "job not found")
        }
        Err(_) => error_response(StatusCode::INTERNAL_SERVER_ERROR, "job store unavailable"),
    }
}

struct BearerSecurity;

impl Modify for BearerSecurity {
    fn modify(&self, document: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = document.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer,
                    ),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    info(title = "Ghost Factory read-only console", version = "1"),
    paths(capabilities::capabilities, jobs, job, openapi),
    components(schemas(
        crate::dto::Capabilities, crate::dto::JobSummary, crate::dto::JobDetail,
        crate::dto::JobsPage, crate::dto::JobStatus, crate::dto::ErrorResponse
    )),
    modifiers(&BearerSecurity)
)]
struct ConsoleApi;

/// Deterministic, framework-independent Utoipa OpenAPI 3.1 console document.
pub fn console_schema() -> utoipa::openapi::OpenApi {
    ConsoleApi::openapi()
}

/// Compact serialization shared by the HTTP endpoint and export example.
pub fn console_schema_json() -> serde_json::Result<String> {
    serde_json::to_string(&console_schema())
}

/// Read the versioned read-only console OpenAPI document.
#[utoipa::path(
    get,
    path = "/api/v1/console/openapi.json",
    operation_id = "getConsoleOpenApi",
    responses(
        (status = 200, description = "OpenAPI 3.1 console contract", body = Object),
        (status = 401, description = "Missing or invalid bearer token", body = ErrorResponse)
    ),
    security(("bearer_auth" = []))
)]
pub async fn openapi(State(state): State<AppState>, request: Request) -> Response {
    if let Some(rejection) = auth_rejection(&state, request.headers()) {
        return rejection;
    }
    Json(console_schema()).into_response()
}
