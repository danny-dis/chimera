// config.rs - Configuration management

use serde::{Deserialize, Serialize};

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    /// HTTP server bind address
    pub host: String,
    /// HTTP server port
    pub port: u16,
    /// Logging level (trace, debug, info, warn, error)
    pub log_level: String,
    /// Root directory for job workspaces
    pub workspace_root: String,
    /// Maximum concurrent jobs
    pub max_concurrent_jobs: usize,
}

impl Config {
    /// Create a new configuration with development defaults
    pub fn dev() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 3000,
            log_level: "info".to_string(),
            workspace_root: "./workspaces".to_string(),
            max_concurrent_jobs: 5,
        }
    }

    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self, crate::error::Error> {
        Ok(Self {
            host: std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: std::env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3000),
            log_level: std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
            workspace_root: std::env::var("WORKSPACE_ROOT")
                .unwrap_or_else(|_| "./workspaces".to_string()),
            max_concurrent_jobs: std::env::var("MAX_CONCURRENT_JOBS")
                .ok()
                .and_then(|m| m.parse().ok())
                .unwrap_or(5),
        })
    }

    /// Get the full bind address (host:port)
    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_config_has_defaults() {
        let config = Config::dev();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 3000);
        assert_eq!(config.log_level, "info");
        assert_eq!(config.max_concurrent_jobs, 5);
    }

    #[test]
    fn bind_address_formats_correctly() {
        let config = Config::dev();
        assert_eq!(config.bind_address(), "127.0.0.1:3000");
    }

    #[test]
    fn from_env_reads_variables() {
        std::env::set_var("HOST", "0.0.0.0");
        std::env::set_var("PORT", "8080");
        std::env::set_var("LOG_LEVEL", "debug");
        std::env::set_var("WORKSPACE_ROOT", "/tmp/ws");
        std::env::set_var("MAX_CONCURRENT_JOBS", "10");

        let config = Config::from_env().unwrap();
        assert_eq!(config.host, "0.0.0.0");
        assert_eq!(config.port, 8080);
        assert_eq!(config.log_level, "debug");
        assert_eq!(config.workspace_root, "/tmp/ws");
        assert_eq!(config.max_concurrent_jobs, 10);

        // Cleanup
        std::env::remove_var("HOST");
        std::env::remove_var("PORT");
        std::env::remove_var("LOG_LEVEL");
        std::env::remove_var("WORKSPACE_ROOT");
        std::env::remove_var("MAX_CONCURRENT_JOBS");
    }
}
