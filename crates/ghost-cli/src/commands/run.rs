// run.rs — `ghost run` command

use crate::bridge::RuntimeBridge;
use clap::Args;
use ghost_core::{
    error::{Error, Result},
    runlog::Verdict,
    worker::RuntimeId,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Args)]
pub struct RunArgs {
    /// Path to the spec markdown file
    #[arg(short, long)]
    pub spec: PathBuf,
    /// Path to the target repository
    #[arg(short, long)]
    pub repo: PathBuf,
    /// Worker runtime: noop | claude-code | codex | opencode | pi | custom:<name>
    #[arg(long, default_value = "noop")]
    pub runtime: String,
    /// Command that runs the target repo's tests (executed via bash)
    #[arg(long)]
    pub test_cmd: Option<String>,
    /// Dry run: parse spec, print the plan, do NOT execute
    #[arg(long)]
    pub dry_run: bool,
    /// Trusted custom-protocol worker executable (literal program, not a shell command)
    #[arg(long)]
    pub worker_program: Option<String>,
    /// One literal worker argument; repeat as needed, use --worker-arg=--flag for flags
    #[arg(long)]
    pub worker_arg: Vec<String>,
    /// Acknowledge that workers inherit host access; worktrees are NOT a sandbox
    #[arg(long)]
    pub allow_trusted_local: bool,
    /// Maximum wall-clock seconds per worker invocation
    #[arg(long, default_value_t = 1800)]
    pub worker_timeout_secs: u64,
}

/// Minimal spec parsed from markdown (shared with engine's specparse)
#[derive(Debug, Clone)]
pub struct ParsedSpec {
    pub title: String,
    pub goal: String,
    pub criteria: Vec<String>,
}

fn parse_spec_minimal(content: &str) -> Result<ParsedSpec> {
    let mut title = String::new();
    let mut goal = String::new();
    let mut criteria = Vec::new();

    let mut in_goal = false;
    let mut in_criteria = false;

    for line in content.lines() {
        if line.starts_with("# Spec:") {
            title = line.trim_start_matches("# Spec:").trim().to_string();
        } else if line.starts_with("## Goal") {
            in_goal = true;
            in_criteria = false;
        } else if line.starts_with("## Acceptance Criteria") {
            in_criteria = true;
            in_goal = false;
        } else if line.starts_with("## ") {
            in_goal = false;
            in_criteria = false;
        } else if in_goal && !line.trim().is_empty() {
            if !goal.is_empty() {
                goal.push('\n');
            }
            goal.push_str(line);
        } else if in_criteria && line.trim_start().starts_with("- [") {
            let criterion = line
                .trim_start()
                .trim_start_matches("- [ ]")
                .trim_start_matches("- [x]")
                .trim();
            if !criterion.is_empty() {
                criteria.push(criterion.to_string());
            }
        }
    }

    Ok(ParsedSpec {
        title,
        goal,
        criteria,
    })
}

pub fn dry_run_report(args: &RunArgs) -> Result<String> {
    let content = std::fs::read_to_string(&args.spec).map_err(ghost_core::error::Error::Io)?;
    let parsed = parse_spec_minimal(&content)?;

    let runtime = requested_runtime(&args.runtime)?;
    // CLI-facing display: "noop" reads better than "custom:noop"
    let runtime_display = match &runtime {
        RuntimeId::Custom(name) if name == "noop" => "noop".to_string(),
        other => other.to_string(),
    };

    let mut report = String::new();
    report.push_str(&format!("Title: {}\n", parsed.title));
    report.push_str(&format!("Goal: {}\n", parsed.goal));
    report.push_str(&format!("Criteria count: {}\n", parsed.criteria.len()));
    report.push_str(&format!("Runtime: {}\n", runtime_display));
    if let Some(cmd) = &args.test_cmd {
        report.push_str(&format!("Test command: {}\n", cmd));
    }

    Ok(report)
}

fn requested_runtime(value: &str) -> Result<RuntimeId> {
    if let Some(name) = value.strip_prefix("custom:") {
        if name.trim().is_empty() {
            return Err(Error::Configuration(
                "Custom runtime name cannot be blank".into(),
            ));
        }
        return Ok(RuntimeId::Custom(name.into()));
    }
    value.parse()
}

pub async fn run_command(args: RunArgs) -> Result<()> {
    let report = crate::commands::check::check_spec(&args.spec)?;
    if report.blocked() {
        return Err(Error::Validation(report.summary()));
    }
    if args.dry_run {
        println!("{}", dry_run_report(&args)?);
        return Ok(());
    }
    let runtime = requested_runtime(&args.runtime)?;
    let name = match &runtime {
        RuntimeId::Custom(name) if name != "noop" && args.runtime.starts_with("custom:") => name.clone(),
        _ => return Err(Error::Configuration("Execution requires a configured custom:<name> worker; noop and native adapters are not executable in this slice".into())),
    };
    let program = args
        .worker_program
        .as_ref()
        .filter(|p| !p.trim().is_empty())
        .ok_or_else(|| Error::Configuration("--worker-program is required".into()))?;
    let test_command = args
        .test_cmd
        .as_ref()
        .filter(|c| !c.trim().is_empty())
        .ok_or_else(|| Error::Configuration("--test-cmd must be nonblank".into()))?;
    if !args.allow_trusted_local {
        return Err(Error::Configuration("Workers and test commands have host access, not sandbox isolation. Use --allow-trusted-local only for code you trust".into()));
    }
    if args.worker_timeout_secs == 0 {
        return Err(Error::Configuration(
            "--worker-timeout-secs must be greater than zero".into(),
        ));
    }
    // Resolve a local executable before changing into the candidate worktree.
    let program = if std::path::Path::new(program).is_file() {
        std::fs::canonicalize(program)?
            .to_string_lossy()
            .into_owned()
    } else {
        program.clone()
    };
    let mut registry = HashMap::new();
    registry.insert(name, (program, args.worker_arg));
    let worker = RuntimeBridge {
        runtime: ghost_runtime::worker::CustomRuntime::new(registry),
        wall_clock_secs: args.worker_timeout_secs,
    };
    let outcome = ghost_engine::slice::runner::run(
        ghost_engine::slice::runner::SliceRunnerConfig {
            repo: args.repo.clone(),
            spec_path: args.spec,
            test_command: test_command.clone(),
            runtime,
            branch_prefix: "ghost/".into(),
            runs_dir: args.repo.join(".ghost/runs"),
        },
        Arc::new(worker),
    )
    .await?;
    eprintln!(
        "Verdict: {}",
        format!("{:?}", outcome.verdict).to_lowercase()
    );
    eprintln!("Run log: {}", outcome.run_log_path.display());
    eprintln!(
        "Evidence: {}",
        outcome.run_log_path.with_extension("evidence.md").display()
    );
    if outcome.verdict != Verdict::Pass {
        return Err(Error::Execution(
            "Run did not pass; candidate and evidence retained for inspection".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn dry_run_report_contains_title_and_criteria() {
        let spec_content = r#"# Spec: Add hello function
## Goal
Add a hello world function to the codebase.
## Acceptance Criteria
- [ ] Function returns "Hello, World!"
- [ ] Function is public
## Out of Scope
- Tests
"#;
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(spec_content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let args = RunArgs {
            spec: temp_file.path().to_path_buf(),
            repo: PathBuf::from("."),
            runtime: "noop".to_string(),
            test_cmd: Some("cargo test".to_string()),
            dry_run: true,
            worker_program: None,
            worker_arg: vec![],
            allow_trusted_local: false,
            worker_timeout_secs: 1800,
        };

        let report = dry_run_report(&args).unwrap();
        assert!(report.contains("Add hello function"));
        assert!(report.contains("Criteria count: 2"));
        assert!(report.contains("Runtime: noop"));
        assert!(report.contains("cargo test"));
    }

    #[tokio::test]
    async fn vague_run_is_rejected_before_creating_run_state() {
        let dir = tempfile::tempdir().unwrap();
        let spec = dir.path().join("vague.md");
        let repo = dir.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        std::fs::write(&spec, "# Spec: Dashboard\n## Goal\nImprove dashboard\n## Acceptance Criteria\n- [ ] Make it better\n").unwrap();
        let args = RunArgs {
            spec,
            repo: repo.clone(),
            runtime: "noop".into(),
            test_cmd: None,
            dry_run: false,
            worker_program: None,
            worker_arg: vec![],
            allow_trusted_local: false,
            worker_timeout_secs: 1800,
        };
        let error = run_command(args).await.unwrap_err();
        assert!(error.to_string().contains("UNCHECKABLE_CRITERION"));
        assert!(!repo.join(".ghost").exists());
    }
}
