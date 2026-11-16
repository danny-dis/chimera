//! Public read-only console projections. Never serialize the domain Job directly.

use ghost_core::job::{Job, JobStatus as CoreJobStatus};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

impl From<CoreJobStatus> for JobStatus {
    fn from(status: CoreJobStatus) -> Self {
        match status {
            CoreJobStatus::Pending => Self::Pending,
            CoreJobStatus::Running => Self::Running,
            CoreJobStatus::Succeeded => Self::Succeeded,
            CoreJobStatus::Failed => Self::Failed,
            CoreJobStatus::Cancelled => Self::Cancelled,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Capabilities {
    pub schema_version: u32,
    pub service: String,
    pub version: String,
    pub console_mode: ConsoleMode,
    pub execution: ExecutionCapabilities,
    pub features: ConsoleFeatures,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConsoleMode {
    ReadOnly,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ExecutionCapabilities {
    /// Attached scheduler configuration, not a worker-health assertion.
    pub enabled: bool,
    pub max_concurrent: usize,
    pub max_queued: usize,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ConsoleFeatures {
    pub jobs: bool,
    pub job_details: bool,
    pub workflows: bool,
    pub history: bool,
    pub artifacts: bool,
    pub research: bool,
    pub inspection: bool,
    pub submit: bool,
    pub cancel: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct JobSummary {
    #[schema(format = Uuid)]
    pub id: String,
    #[serde(rename = "type")]
    pub job_type: String,
    pub status: JobStatus,
    #[schema(format = DateTime)]
    pub created_at: String,
    #[schema(format = DateTime)]
    pub updated_at: String,
    /// Untrusted operator text, limited to 512 Unicode scalar values.
    #[schema(required = true, nullable = true, max_length = 512)]
    pub description: Option<String>,
    pub description_truncated: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct JobDetail {
    #[schema(format = Uuid)]
    pub id: String,
    #[serde(rename = "type")]
    pub job_type: String,
    pub status: JobStatus,
    #[schema(format = DateTime)]
    pub created_at: String,
    #[schema(format = DateTime)]
    pub updated_at: String,
    #[schema(required = true, nullable = true, max_length = 512)]
    pub description: Option<String>,
    pub description_truncated: bool,
    /// Untrusted operator text; truncation does not redact secrets.
    #[schema(required = true, nullable = true, max_length = 8192)]
    pub error: Option<String>,
    pub error_truncated: bool,
    /// Only availability is exposed, never raw result contents or paths.
    pub result_available: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct JobsPage {
    pub jobs: Vec<JobSummary>,
    #[schema(required = true, nullable = true, max_length = 1024)]
    pub next_cursor: Option<String>,
    pub consistency: Consistency,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Consistency {
    Live,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
}

/// Count scalar values, not bytes or grapheme clusters; preserve explicit nulls.
fn bounded_text(value: Option<&str>, limit: usize) -> (Option<String>, bool) {
    match value {
        None => (None, false),
        Some(text) => match text.char_indices().nth(limit) {
            Some((end, _)) => (Some(text[..end].to_owned()), true),
            None => (Some(text.to_owned()), false),
        },
    }
}

impl From<&Job> for JobSummary {
    fn from(job: &Job) -> Self {
        let (description, description_truncated) = bounded_text(job.description.as_deref(), 512);
        Self {
            id: job.id.to_string(),
            job_type: job.job_type.to_string(),
            status: job.status.into(),
            created_at: job.created_at.to_rfc3339(),
            updated_at: job.updated_at.to_rfc3339(),
            description,
            description_truncated,
        }
    }
}

impl From<&Job> for JobDetail {
    fn from(job: &Job) -> Self {
        let summary = JobSummary::from(job);
        let (error, error_truncated) = bounded_text(job.error.as_deref(), 8192);
        Self {
            id: summary.id,
            job_type: summary.job_type,
            status: summary.status,
            created_at: summary.created_at,
            updated_at: summary.updated_at,
            description: summary.description,
            description_truncated: summary.description_truncated,
            error,
            error_truncated,
            result_available: job.result.is_some(),
        }
    }
}
