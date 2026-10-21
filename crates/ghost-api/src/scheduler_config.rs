// scheduler_config.rs — Safe runtime configuration for the trusted-local scheduler.
//
// Endpoint / job-input contract (for the CLI lane; also enforced here):
//
// POST /api/v1/jobs accepts JSON:
// {
//   "type": "analyze|generate|modify|verify|repair|transform|maintain",
//   "description": "optional human-readable text",
//   "input": {
//     "spec_path": "<absolute or server-relative path to spec markdown>" (required),
//     "repo": "<path to target Git repository root>" (required),
//     "test_cmd": "<nonblank shell verification command>" (required, alias "test_command"),
//     "runtime": "custom:<worker-name>" (required; noop/native adapters rejected),
//     "worker_program": "<literal executable path>" (required),
//     "worker_arg": ["<literal arg>", ...] (optional, repeatable, no shell interpolation),
//     "worker_timeout_secs": 1800 (optional, 1..=3600, default 60 for API jobs),
//     "allow_trusted_local": true (required literal true: host-execution acknowledgement)
//   }
// }
//
// GET /api/v1/jobs -> { "jobs": [ job, ... ] } newest first.
// GET /api/v1/jobs/:id -> job.
// POST /api/v1/jobs/:id/cancel -> job (200) or 409 if already terminal, 404 unknown, 400 malformed id.
//
// Job JSON shape:
// { "id", "type", "status" (pending|running|succeeded|failed|cancelled),
//   "created_at", "updated_at", "description", "result", "error" }
// On final success, `result` carries retained evidence references:
// { "verdict": "pass", "run_log": "<path>.jsonl", "evidence": "<path>.evidence.md",
//   "patch": "<path>.patch", "branch": "ghost/<job-id>", "worktree": "<retained path>" }
// On verification failure, status is failed with `error` set and `result`
// carrying the same evidence refs when available. Worker exit 0 alone never
// maps to succeeded; only slice verification Pass does.
//
// Auth contract:
// - Default bind is loopback (127.0.0.1). Remote bind (any other host)
//   REQUIRES GHOST_API_TOKEN to be configured or the server refuses to start.
// - When a token is configured, POST /api/v1/jobs and
//   POST /api/v1/jobs/:id/cancel REQUIRE `Authorization: Bearer <token>`.
//   GET endpoints also require it when a token is configured (defense in
//   depth; health stays open). Bad/missing tokens -> 401, never logged.
// - No CORS browser-execution layer is added (no permissive
//   Access-Control-Allow-Origin *).
//
// Environment contract (ghost-server):
//   HOST=127.0.0.1 (default) | PORT=3000 | WORKSPACE_ROOT=./workspaces
//   JOB_STORE_ROOT=./.ghost/jobs | GHOST_RUNS_DIR=./.ghost/runs
//   GHOST_MAX_CONCURRENT=2 (1..=8) | GHOST_MAX_QUEUED=16 (>= max_concurrent)
//   GHOST_ALLOW_TRUSTED_LOCAL=1 (required to enable host execution/scheduler)
//   GHOST_API_TOKEN=<bearer> (required for non-loopback bind)

use ghost_core::error::{Error, Result};
use ghost_core::job::JobType;
use std::path::PathBuf;

/// Validated execution request extracted from a job's `input`.
#[derive(Debug, Clone)]
pub struct ExecutionSpec {
    pub spec_path: PathBuf,
    pub repo: PathBuf,
    pub test_command: String,
    pub runtime_name: String,
    pub worker_program: String,
    pub worker_args: Vec<String>,
    pub worker_timeout_secs: u64,
}

impl ExecutionSpec {
    /// Parse + validate BEFORE any durable dispatch. All failures are
    /// `Error::Validation` (mapped to HTTP 400). Nothing is created.
    pub fn parse(job_type: JobType, input: &serde_json::Value) -> Result<Self> {
        if job_type == JobType::InspectStatic {
            return Err(Error::Validation(
                "inspect_static requires static inspection admission, not a builder execution spec"
                    .into(),
            ));
        }
        let get_str = |keys: &[&str]| -> Option<String> {
            for k in keys {
                if let Some(v) = input.get(*k).and_then(|v| v.as_str()) {
                    return Some(v.to_string());
                }
            }
            None
        };
        // Explicit host-execution acknowledgement: must be literal true.
        let ack = input
            .get("allow_trusted_local")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !ack {
            return Err(Error::Validation(
                "input.allow_trusted_local must be true: workers and verification commands have host access, not sandbox isolation"
                    .into(),
            ));
        }
        let spec_path = get_str(&["spec_path"])
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                Error::Validation("input.spec_path is required (path to spec markdown)".into())
            })?;
        let repo = get_str(&["repo"])
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                Error::Validation(
                    "input.repo is required (path to target Git repository root)".into(),
                )
            })?;
        let test_command = get_str(&["test_cmd", "test_command"])
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                Error::Validation("input.test_cmd must be a nonblank verification command".into())
            })?;
        let runtime = get_str(&["runtime"])
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                Error::Validation("input.runtime is required (custom:<worker-name>)".into())
            })?;
        // Reject unsupported execution before dispatch: only custom workers run.
        let runtime_name = if let Some(name) = runtime.strip_prefix("custom:") {
            let name = name.trim();
            if name.is_empty() {
                return Err(Error::Validation(
                    "input.runtime custom name cannot be blank".into(),
                ));
            }
            if name == "noop" {
                return Err(Error::Validation(
                    "input.runtime custom:noop is a test fixture, not an executable worker".into(),
                ));
            }
            name.to_string()
        } else {
            return Err(Error::Validation(format!(
                "unsupported runtime '{}': execution requires a configured custom:<name> worker; noop and native adapters are not executable in this slice",
                runtime
            )));
        };
        let worker_program = get_str(&["worker_program"])
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                Error::Validation(
                    "input.worker_program is required (literal executable path)".into(),
                )
            })?;
        let worker_args = match input.get("worker_arg").or_else(|| input.get("worker_args")) {
            None => Vec::new(),
            Some(value) => value
                .as_array()
                .ok_or_else(|| {
                    Error::Validation("input.worker_arg must be an array of strings".into())
                })?
                .iter()
                .map(|value| {
                    value.as_str().map(str::to_owned).ok_or_else(|| {
                        Error::Validation("input.worker_arg must contain only strings".into())
                    })
                })
                .collect::<Result<Vec<_>>>()?,
        };
        let worker_timeout_secs = match input.get("worker_timeout_secs") {
            None => 60,
            Some(value) => value.as_u64().ok_or_else(|| {
                Error::Validation("input.worker_timeout_secs must be an integer in 1..=3600".into())
            })?,
        };
        if worker_timeout_secs == 0 || worker_timeout_secs > 3600 {
            return Err(Error::Validation(
                "input.worker_timeout_secs must be in 1..=3600".into(),
            ));
        }
        // Spec file must exist and be checkable NOW (before dispatch).
        let spec_pb = PathBuf::from(&spec_path);
        let parsed = ghost_engine::slice::specparse::parse(&spec_pb).map_err(|e| {
            Error::Validation(format!("unparsable spec_path '{}': {}", spec_path, e))
        })?;
        let report = ghost_engine::slice::intake::validate(&parsed);
        if report.blocked() {
            return Err(Error::Validation(format!(
                "spec rejected before dispatch: {}",
                report.summary()
            )));
        }
        if !PathBuf::from(&repo).exists() {
            return Err(Error::Validation(format!(
                "input.repo does not exist: {}",
                repo
            )));
        }
        Ok(Self {
            spec_path: spec_pb,
            repo: PathBuf::from(&repo),
            test_command,
            runtime_name,
            worker_program,
            worker_args,
            worker_timeout_secs,
        })
    }
}

/// Bounded scheduler configuration. Safe defaults: small parallelism, explicit
/// enable flag owned by the server (env), never silently executing host code.
#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    /// Master switch. `AppState::new` leaves this false (legacy: jobs stay
    /// Pending). The server enables it only with GHOST_ALLOW_TRUSTED_LOCAL=1.
    pub enabled: bool,
    pub max_concurrent: usize,
    pub max_queued: usize,
    pub runs_dir: PathBuf,
    pub branch_prefix: String,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_concurrent: 2,
            max_queued: 16,
            runs_dir: PathBuf::from("./.ghost/runs"),
            branch_prefix: "ghost/".to_string(),
        }
    }
}

impl SchedulerConfig {
    pub fn validate(&self) -> Result<()> {
        if self.max_concurrent == 0 || self.max_concurrent > 8 {
            return Err(Error::Validation("max_concurrent must be in 1..=8".into()));
        }
        if self.max_queued < self.max_concurrent {
            return Err(Error::Validation(
                "max_queued must be >= max_concurrent".into(),
            ));
        }
        if self.branch_prefix.trim().is_empty() {
            return Err(Error::Validation("branch_prefix cannot be blank".into()));
        }
        Ok(())
    }

    pub fn enabled_with_bounds(
        max_concurrent: usize,
        max_queued: usize,
        runs_dir: PathBuf,
    ) -> Result<Self> {
        let cfg = Self {
            enabled: true,
            max_concurrent,
            max_queued,
            runs_dir,
            branch_prefix: "ghost/".to_string(),
        };
        cfg.validate()?;
        Ok(cfg)
    }
}

/// Loopback check for the secure-server rule.
pub fn is_loopback_host(host: &str) -> bool {
    let h = host.trim().to_lowercase();
    h == "127.0.0.1" || h == "localhost" || h == "::1" || h == "[::1]"
}

/// Constant-time-ish bearer comparison (length + bytes; no early string log).
/// Returns true only when both are non-empty and equal.
pub fn bearer_valid(presented: Option<&str>, expected: &str) -> bool {
    let Some(p) = presented else { return false };
    if expected.is_empty() || p.is_empty() {
        return false;
    }
    let a = p.as_bytes();
    let b = expected.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Extract `Bearer <token>` from a HeaderMap without logging the value.
pub fn extract_bearer(headers: &axum::http::HeaderMap) -> Option<String> {
    let v = headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?;
    let token = v.strip_prefix("Bearer ")?;
    if token.trim().is_empty() {
        return None;
    }
    Some(token.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_spec(dir: &std::path::Path) -> PathBuf {
        let p = dir.join("spec.md");
        std::fs::write(
            &p,
            "# Spec: hello\n\n## Goal\nAdd a hello file\n\n## Acceptance Criteria\n- [ ] GHOST_RESULT.md exists\n\n## Out of Scope\n- nothing\n",
        )
        .unwrap();
        p
    }

    fn base_input(spec: &str, repo: &str) -> serde_json::Value {
        serde_json::json!({
            "spec_path": spec,
            "repo": repo,
            "test_cmd": "[ -f GHOST_RESULT.md ]",
            "runtime": "custom:my-worker",
            "worker_program": "python",
            "worker_arg": [],
            "worker_timeout_secs": 60,
            "allow_trusted_local": true
        })
    }

    #[test]
    fn ree_boundary_builder_parser_rejects_inspection_with_valid_builder_input() {
        let dir = tempfile::tempdir().unwrap();
        let spec = write_spec(dir.path());
        let input = base_input(&spec.to_string_lossy(), dir.path().to_str().unwrap());
        for job_type in [
            JobType::Analyze,
            JobType::Generate,
            JobType::Modify,
            JobType::Verify,
            JobType::Repair,
            JobType::Transform,
            JobType::Maintain,
        ] {
            ExecutionSpec::parse(job_type, &input).unwrap();
        }
        let err = ExecutionSpec::parse(JobType::InspectStatic, &input).unwrap_err();
        assert!(matches!(err, Error::Validation(_)));
        assert!(err.to_string().contains("inspect_static"));
        assert!(
            ExecutionSpec::parse(JobType::InspectStatic, &serde_json::json!({}))
                .unwrap_err()
                .to_string()
                .contains("inspect_static")
        );
    }

    #[test]
    fn rejects_missing_ack_before_dispatch() {
        let dir = tempfile::tempdir().unwrap();
        let spec = write_spec(dir.path());
        let mut input = base_input(&spec.to_string_lossy(), "/tmp");
        input["allow_trusted_local"] = serde_json::json!(false);
        let err = ExecutionSpec::parse(JobType::Generate, &input).unwrap_err();
        assert!(err.to_string().contains("allow_trusted_local"));
    }

    #[test]
    fn rejects_noop_and_native_runtimes() {
        let dir = tempfile::tempdir().unwrap();
        let spec = write_spec(dir.path());
        for rt in ["noop", "custom:noop", "codex", "claude-code", ""] {
            let mut input = base_input(&spec.to_string_lossy(), dir.path().to_str().unwrap());
            input["runtime"] = serde_json::json!(rt);
            assert!(
                ExecutionSpec::parse(JobType::Generate, &input).is_err(),
                "runtime {} should be rejected",
                rt
            );
        }
    }

    #[test]
    fn rejects_blank_test_cmd_and_bad_timeout() {
        let dir = tempfile::tempdir().unwrap();
        let spec = write_spec(dir.path());
        let mut input = base_input(&spec.to_string_lossy(), dir.path().to_str().unwrap());
        input["test_cmd"] = serde_json::json!("   ");
        assert!(ExecutionSpec::parse(JobType::Generate, &input).is_err());
        let mut input = base_input(&spec.to_string_lossy(), dir.path().to_str().unwrap());
        input["worker_timeout_secs"] = serde_json::json!(0);
        assert!(ExecutionSpec::parse(JobType::Generate, &input).is_err());
    }

    #[test]
    fn rejects_vague_spec_before_dispatch() {
        let dir = tempfile::tempdir().unwrap();
        let vague = dir.path().join("vague.md");
        std::fs::write(
            &vague,
            "# Spec: Dashboard\n## Goal\nImprove dashboard\n## Acceptance Criteria\n- [ ] Make it better\n",
        )
        .unwrap();
        let input = base_input(&vague.to_string_lossy(), dir.path().to_str().unwrap());
        let err = ExecutionSpec::parse(JobType::Generate, &input).unwrap_err();
        assert!(err.to_string().contains("UNCHECKABLE_CRITERION"));
    }

    #[test]
    fn rejects_malformed_optional_execution_fields() {
        let dir = tempfile::tempdir().unwrap();
        let spec = write_spec(dir.path());
        for (key, value) in [
            ("worker_arg", serde_json::json!(["valid", 42])),
            ("worker_arg", serde_json::json!("not-an-array")),
            ("worker_timeout_secs", serde_json::json!("unbounded")),
            ("worker_timeout_secs", serde_json::json!(-1)),
        ] {
            let mut input = base_input(&spec.to_string_lossy(), dir.path().to_str().unwrap());
            input[key] = value;
            assert!(
                ExecutionSpec::parse(JobType::Generate, &input).is_err(),
                "malformed {key} was silently accepted"
            );
        }
    }

    #[test]
    fn loopback_and_bearer_helpers() {
        assert!(is_loopback_host("127.0.0.1"));
        assert!(is_loopback_host("localhost"));
        assert!(!is_loopback_host("0.0.0.0"));
        assert!(bearer_valid(Some("abc"), "abc"));
        assert!(!bearer_valid(Some("abc"), "abd"));
        assert!(!bearer_valid(None, "abc"));
        assert!(!bearer_valid(Some(""), ""));
    }
}
