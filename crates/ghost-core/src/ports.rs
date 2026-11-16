// ports.rs - Interfaces/traits for external capabilities

use crate::error::Result;
use crate::event::Event;
use crate::ids::JobId;
use async_trait::async_trait;
use std::path::{Path, PathBuf};

// === Executor ===

/// Result of executing a command
#[derive(Debug, Clone)]
pub struct ExecutionResult {
    /// Standard output
    pub stdout: String,
    /// Standard error
    pub stderr: String,
    /// Exit code (0 = success)
    pub exit_code: i32,
    /// Execution duration in milliseconds
    pub duration_ms: u64,
}

impl ExecutionResult {
    /// Check if the command succeeded
    pub fn success(&self) -> bool {
        self.exit_code == 0
    }
}

/// A command to execute
#[derive(Debug, Clone)]
pub struct Command {
    /// The program to run
    pub program: String,
    /// Arguments to the program
    pub args: Vec<String>,
    /// Working directory (if None, uses workspace default)
    pub working_dir: Option<PathBuf>,
    /// Environment variables
    pub env: Vec<(String, String)>,
    /// Timeout in seconds (if None, uses default)
    pub timeout_seconds: Option<u64>,
}

impl Command {
    /// Create a new command
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            working_dir: None,
            env: Vec::new(),
            timeout_seconds: None,
        }
    }

    /// Add an argument
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// Add multiple arguments
    pub fn args(mut self, args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.args.extend(args.into_iter().map(|a| a.into()));
        self
    }

    /// Set working directory
    pub fn working_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.working_dir = Some(dir.into());
        self
    }

    /// Set an environment variable
    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    /// Set timeout
    pub fn timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = Some(seconds);
        self
    }
}

/// Trait for executing commands
///
/// Implementations can be local shell, Docker, Kubernetes, etc.
#[async_trait]
pub trait Executor: Send + Sync {
    /// Execute a command and return the result
    async fn execute(&self, command: &Command) -> Result<ExecutionResult>;
}

// === Repository Provider ===

/// Information about a repository
#[derive(Debug, Clone)]
pub struct RepositoryInfo {
    /// The URL of the repository
    pub url: String,
    /// The default branch
    pub default_branch: String,
    /// The latest commit SHA (if known)
    pub latest_commit: Option<String>,
}

/// Trait for repository operations
#[async_trait]
pub trait RepositoryProvider: Send + Sync {
    /// Clone a repository to a local path
    async fn clone(&self, url: &str, dest: &Path) -> Result<()>;

    /// Get repository information
    async fn info(&self, url: &str) -> Result<RepositoryInfo>;

    /// Check if the URL is valid for this provider
    fn supports(&self, url: &str) -> bool;
}

// === Workspace Manager ===

/// Trait for managing job workspaces
#[async_trait]
pub trait WorkspaceManager: Send + Sync {
    /// Create a workspace directory for a job
    async fn create(&self, job_id: JobId) -> Result<PathBuf>;

    /// Get the path to a job's workspace
    async fn path(&self, job_id: JobId) -> Result<PathBuf>;

    /// Check if a workspace exists
    async fn exists(&self, job_id: JobId) -> bool;

    /// Delete a job's workspace
    async fn delete(&self, job_id: JobId) -> Result<()>;

    /// List all workspace job IDs
    async fn list(&self) -> Result<Vec<JobId>>;

    /// Get the total size of a workspace in bytes
    async fn size(&self, job_id: JobId) -> Result<u64>;
}

// === Event Bus ===

/// Trait for publishing and subscribing to events
#[async_trait]
pub trait EventBus: Send + Sync {
    /// Publish an event
    async fn publish(&self, event: Event) -> Result<()>;

    /// Subscribe to events (returns a receiver)
    async fn subscribe(&self) -> tokio::sync::broadcast::Receiver<Event>;
}

// === Job Store ===

/// Durable storage for jobs.
///
/// Factory truth must survive process restarts and worker/model replacement
/// (see DECISIONS.md: "Durable lineage"). Implementations may be a local
/// directory of JSON records, SQLite, Postgres, etc.
#[async_trait]
pub trait JobStore: Send + Sync {
    /// Persist a new job. Fails if the id already exists.
    async fn create(&self, job: &crate::job::Job) -> Result<()>;

    /// Fetch a job by id.
    async fn get(&self, id: JobId) -> Result<crate::job::Job>;

    /// Persist changes to an existing job. Fails if it does not exist.
    async fn update(&self, job: &crate::job::Job) -> Result<()>;

    /// List all jobs, newest first.
    async fn list(&self) -> Result<Vec<crate::job::Job>>;

    /// Optional bounded console read. Refuse rather than silently truncate or
    /// fall back to the legacy unbounded list. Existing providers stay compatible.
    async fn list_bounded(
        &self,
        max_records: usize,
        max_bytes: usize,
    ) -> Result<Vec<crate::job::Job>> {
        let _ = (max_records, max_bytes);
        Err(crate::error::Error::Configuration(
            "bounded console reads unsupported".into(),
        ))
    }

    /// Optional bounded single-record read; raw input/results still obey the cap.
    async fn get_bounded(&self, id: JobId, max_bytes: usize) -> Result<crate::job::Job> {
        let _ = (id, max_bytes);
        Err(crate::error::Error::Configuration(
            "bounded console reads unsupported".into(),
        ))
    }

    /// Remove a job record. Returns Ok(()) even if it was already absent.
    async fn delete(&self, id: JobId) -> Result<()>;

    /// True if a job with this id exists.
    async fn exists(&self, id: JobId) -> bool;

    /// Atomically replace the stored record with `replacement` iff the stored
    /// record's serialized state exactly equals `expected`.
    ///
    /// Returns `Ok(true)` when the replacement was committed, `Ok(false)` when
    /// the stored state was absent or differed from `expected` (stale snapshot;
    /// nothing is written in that case).
    ///
    /// The default implementation explicitly fails with an "unsupported" error.
    /// Implementors MUST override this with an atomic check-and-set and MUST
    /// NOT emulate it with a separate `get` followed by `update`: that
    /// read/write split is racy and lets a stale worker erase a committed
    /// cancellation. `FileJobStore` compares the exact serialized `expected`
    /// state while holding a per-record inter-process lock before committing.
    async fn compare_and_set(
        &self,
        expected: &crate::job::Job,
        replacement: &crate::job::Job,
    ) -> Result<bool> {
        let _ = (expected, replacement);
        Err(crate::error::Error::Validation(
            "compare_and_set is not supported by this JobStore implementation".to_string(),
        ))
    }
}

// === Model Provider ===

/// A message in a conversation
#[derive(Debug, Clone)]
pub struct Message {
    /// The role of the sender
    pub role: MessageRole,
    /// The content of the message
    pub content: String,
}

/// The role of a message sender
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

/// A request to a model
#[derive(Debug, Clone)]
pub struct ModelRequest {
    /// The conversation history
    pub messages: Vec<Message>,
    /// The model to use
    pub model: Option<String>,
    /// Maximum tokens to generate
    pub max_tokens: Option<u32>,
    /// Temperature (0.0 = deterministic, higher = more random)
    pub temperature: Option<f32>,
}

/// A response from a model
#[derive(Debug, Clone)]
pub struct ModelResponse {
    /// The generated text
    pub content: String,
    /// Tokens used (if known)
    pub tokens_used: Option<u32>,
    /// The model that was used
    pub model: String,
}

/// Trait for LLM model providers
#[async_trait]
pub trait ModelProvider: Send + Sync {
    /// Generate a response
    async fn generate(&self, request: &ModelRequest) -> Result<ModelResponse>;

    /// List available models
    async fn list_models(&self) -> Result<Vec<String>>;

    /// Check if the provider is available/healthy
    async fn health(&self) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execution_result_success() {
        let result_success = ExecutionResult {
            stdout: "ok".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            duration_ms: 100,
        };
        assert!(result_success.success());

        let result_fail = ExecutionResult {
            stdout: "".to_string(),
            stderr: "error".to_string(),
            exit_code: 1,
            duration_ms: 100,
        };
        assert!(!result_fail.success());
    }

    #[test]
    fn command_builder() {
        let cmd = Command::new("git")
            .arg("clone")
            .arg("https://github.com/example/repo")
            .working_dir("/tmp")
            .env("GIT_TERMINAL_PROMPT", "0")
            .timeout(30);
        assert_eq!(cmd.program, "git");
        assert_eq!(cmd.args, vec!["clone", "https://github.com/example/repo"]);
        assert_eq!(cmd.working_dir, Some(PathBuf::from("/tmp")));
        assert_eq!(
            cmd.env,
            vec![("GIT_TERMINAL_PROMPT".to_string(), "0".to_string())]
        );
        assert_eq!(cmd.timeout_seconds, Some(30));
    }

    #[test]
    fn message_role_equality() {
        assert_eq!(MessageRole::User, MessageRole::User);
        assert_ne!(MessageRole::User, MessageRole::Assistant);
    }

    #[test]
    fn model_request_has_defaults() {
        let request = ModelRequest {
            messages: vec![],
            model: None,
            max_tokens: None,
            temperature: None,
        };
        assert!(request.messages.is_empty());
        assert!(request.model.is_none());
    }
}
