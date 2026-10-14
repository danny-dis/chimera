use thiserror::Error;

pub type Result<T> = std::result::Result<T, ResearchError>;

#[derive(Debug, Error)]
pub enum ResearchError {
    #[error("JSON input is {actual} bytes, exceeding limit {limit}")]
    InputTooLarge { actual: usize, limit: usize },
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid research contract: {0}")]
    Validation(String),
    #[error("unsupported research schema version: {0}")]
    UnsupportedVersion(u32),
    #[error("confirmatory studies require unsupported confirmation provenance")]
    ConfirmationUnsupported,
}
