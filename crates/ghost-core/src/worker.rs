// worker.rs — Worker Runtime Protocol types (see docs/WORKER-RUNTIME-PROTOCOL.md)
// The factory NEVER trusts agent prose. Diffs are captured by the factory.

use crate::ids::{JobId, TaskId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Which runtime adapter executes the work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum RuntimeId {
    ClaudeCode,
    Codex,
    OpenCode,
    Pi,
    Custom(String),
}

impl std::fmt::Display for RuntimeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuntimeId::ClaudeCode => write!(f, "claude-code"),
            RuntimeId::Codex => write!(f, "codex"),
            RuntimeId::OpenCode => write!(f, "opencode"),
            RuntimeId::Pi => write!(f, "pi"),
            RuntimeId::Custom(name) => write!(f, "custom:{}", name),
        }
    }
}

impl std::str::FromStr for RuntimeId {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "claude-code" | "claude" => Ok(RuntimeId::ClaudeCode),
            "codex" => Ok(RuntimeId::Codex),
            "opencode" => Ok(RuntimeId::OpenCode),
            "pi" => Ok(RuntimeId::Pi),
            other => Ok(RuntimeId::Custom(other.to_string())),
        }
    }
}

/// What tools/filesystems/network a worker may touch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PermissionSet {
    /// Tool names the worker may use (runtime-specific semantics, e.g. bash, edit, read).
    pub allowed_tools: Vec<String>,
    /// True if network egress is permitted.
    pub network: bool,
    /// Extra writable directories outside the workspace.
    pub extra_write_dirs: Vec<PathBuf>,
}

impl Default for PermissionSet {
    fn default() -> Self {
        Self {
            allowed_tools: vec!["read".into(), "edit".into(), "write".into(), "bash".into()],
            network: false,
            extra_write_dirs: vec![],
        }
    }
}

impl PermissionSet {
    /// A read-only worker: cannot modify anything.
    pub fn read_only() -> Self {
        Self {
            allowed_tools: vec!["read".into(), "grep".into(), "find".into(), "ls".into()],
            network: false,
            extra_write_dirs: vec![],
        }
    }
}

/// Hard budgets for one worker execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeBudgets {
    /// Maximum wall-clock seconds.
    pub wall_clock_secs: u64,
    /// Kill if no significant event for this many seconds (stall watchdog).
    pub stall_timeout_secs: u64,
    /// Maximum repair/retry attempts (factory-driven, fresh context each).
    pub max_retries: u32,
}

impl Default for NodeBudgets {
    fn default() -> Self {
        Self {
            wall_clock_secs: 1800,
            stall_timeout_secs: 120,
            max_retries: 2,
        }
    }
}

/// What the factory asks a runtime to do.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerRequest {
    pub task_id: TaskId,
    pub job_id: JobId,
    /// Isolated workspace path (worktree or container mount).
    pub workspace: PathBuf,
    /// Compiled task context — the prompt, NOT a repo dump.
    pub prompt: String,
    /// Which runtime adapter to use.
    pub runtime: RuntimeId,
    /// Model override hint (resolved by DMR-X in full builds; optional in slice).
    pub model: Option<String>,
    pub permissions: PermissionSet,
    pub budgets: NodeBudgets,
    /// Brokered env vars ONLY. Never global secrets.
    pub env: HashMap<String, String>,
}

/// Token/cost accounting for a worker run.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageReport {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub cost_usd: Option<f64>,
    pub wall_secs: Option<f64>,
}

/// What a runtime must return. The factory captures the diff itself.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerResult {
    /// Process exit code (mandatory, authoritative for process health).
    pub exit_code: i32,
    /// Agent's final message (informational only — NEVER an acceptance signal).
    pub final_message: Option<String>,
    /// Path to the persisted NDJSON event log.
    pub event_log: PathBuf,
    pub usage: UsageReport,
}

/// Normalized event types every adapter must map native events onto.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkerEvent {
    Started {
        worker_id: String,
        model: Option<String>,
    },
    ToolCall {
        tool: String,
        summary: String,
    },
    Message {
        text: String,
    },
    Usage {
        input_tokens: Option<u64>,
        output_tokens: Option<u64>,
        cost_usd: Option<f64>,
    },
    Error {
        message: String,
        recoverable: bool,
    },
    Finished {
        exit_code: i32,
    },
}

/// Capabilities a runtime adapter may declare.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct RuntimeCaps {
    pub resume: bool,
    pub schema_output: bool,
    pub server_mode: bool,
    pub steering: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_id_roundtrip() {
        for id in ["claude-code", "codex", "opencode", "pi"] {
            let parsed: RuntimeId = id.parse().unwrap();
            assert_eq!(parsed.to_string(), id);
        }
        let custom: RuntimeId = "my-agent".parse().unwrap();
        assert!(matches!(custom, RuntimeId::Custom(_)));
    }

    #[test]
    fn worker_request_serializes() {
        let req = WorkerRequest {
            task_id: TaskId::new(),
            job_id: JobId::new(),
            workspace: "/tmp/ws".into(),
            prompt: "do the thing".into(),
            runtime: RuntimeId::Codex,
            model: None,
            permissions: PermissionSet::default(),
            budgets: NodeBudgets::default(),
            env: HashMap::new(),
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("codex"));
        let back: WorkerRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(back.runtime, RuntimeId::Codex);
    }

    #[test]
    fn read_only_permissions() {
        let p = PermissionSet::read_only();
        assert!(!p.allowed_tools.contains(&"edit".to_string()));
        assert!(!p.network);
    }
}
