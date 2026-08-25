// error.rs - Error types

use thiserror::Error;

/// Result type alias for Ghost Core operations
pub type Result<T> = std::result::Result<T, Error>;

/// Core error types
#[derive(Debug, Error)]
pub enum Error {
    // Validation errors
    #[error("Validation error: {0}")]
    Validation(String),

    // Not found errors
    #[error("Not found: {0}")]
    NotFound(String),

    // Configuration errors
    #[error("Configuration error: {0}")]
    Configuration(String),

    // Execution errors
    #[error("Execution error: {0}")]
    Execution(String),

    // Repository errors
    #[error("Repository error: {0}")]
    Repository(String),

    // Provider errors (LLM, Git, etc.)
    #[error("Provider error: {0}")]
    Provider(String),

    // Internal errors
    #[error("Internal error: {0}")]
    Internal(String),

    // Serialization errors
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    // IO errors
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl Error {
    /// Check if this is a validation error
    pub fn is_validation(&self) -> bool {
        matches!(self, Error::Validation(_))
    }

    /// Check if this is a not-found error
    pub fn is_not_found(&self) -> bool {
        matches!(self, Error::NotFound(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_error_display() {
        let err = Error::Validation("bad input".to_string());
        assert_eq!(err.to_string(), "Validation error: bad input");
    }

    #[test]
    fn not_found_error_display() {
        let err = Error::NotFound("job 123".to_string());
        assert_eq!(err.to_string(), "Not found: job 123");
    }

    #[test]
    fn is_validation_works() {
        let err = Error::Validation("x".to_string());
        assert!(err.is_validation());
        assert!(!err.is_not_found());
    }

    #[test]
    fn is_not_found_works() {
        let err = Error::NotFound("y".to_string());
        assert!(err.is_not_found());
        assert!(!err.is_validation());
    }
}
