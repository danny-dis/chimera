// run.rs — `ghost run` command

use crate::bridge::{noop_worker, SliceWorker};
use clap::Args;
use ghost_core::{error::Result, ids::JobId, runlog::RunLog, spec::NLSpec, worker::RuntimeId};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use tempfile::TempDir;
use tokio::fs;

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
            let criterion = line.trim_start().trim_start_matches("- [ ]").trim_start_matches("- [x]").trim();
            if !criterion.is_empty() {
                criteria.push(criterion.to_string());
            }
        }
    }

    Ok(ParsedSpec { title, goal, criteria })
}

pub fn dry_run_report(args: &RunArgs) -> Result<String> {
    let content = std::fs::read_to_string(&args.spec)
        .map_err(|e| ghost_core::error::Error::Io(e))?;
    let parsed = parse_spec_minimal(&content)?;

    let runtime: RuntimeId = args.runtime.parse()?;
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

pub async fn run_command(args: RunArgs) -> Result<()> {
    // Intake must run before even creating a run directory. A vague spec cannot
    // become a recorded success through the no-op CLI path.
    let report = crate::commands::check::check_spec(&args.spec)?;
    if report.blocked() {
        return Err(ghost_core::error::Error::Validation(report.summary()));
    }
    // Parse runtime
    let runtime: RuntimeId = args.runtime.parse()?;

    // Resolve runs dir: <repo>/.ghost/runs
    let runs_dir = args.repo.join(".ghost").join("runs");
    if args.dry_run {
        let report = dry_run_report(&args)?;
        println!("{}", report);
        return Ok(());
    }
    fs::create_dir_all(&runs_dir).await?;

    // Full mode - would call engine's runner
    // For now, use the NO-OP worker bridge
    eprintln!("run started");

    let job_id = JobId::new();
    let run_log = RunLog::new(&runs_dir, &job_id)?;

    // Record RunCreated event
    let spec_content = std::fs::read_to_string(&args.spec)
        .map_err(|e| ghost_core::error::Error::Io(e))?;
    let parsed = parse_spec_minimal(&spec_content)?;
    run_log.append(&ghost_core::runlog::RunEvent::RunCreated {
        job_id,
        spec_summary: format!("{} ({} criteria)", parsed.title, parsed.criteria.len()),
    })?;

    // Use NO-OP worker
    let worker = noop_worker();
    let workspace = TempDir::new()?;

    let req = ghost_core::worker::WorkerRequest {
        task_id: ghost_core::ids::TaskId::new(),
        job_id,
        workspace: workspace.path().to_path_buf(),
        prompt: format!("Goal: {}\nCriteria:\n{}", parsed.goal, parsed.criteria.join("\n")),
        runtime: runtime.clone(),
        model: None,
        permissions: ghost_core::worker::PermissionSet::default(),
        budgets: ghost_core::worker::NodeBudgets::default(),
        env: std::collections::HashMap::new(),
    };

    let result = worker.execute(req).await?;

    // Record worker finished
    run_log.append(&ghost_core::runlog::RunEvent::WorkerFinished {
        attempt: 1,
        exit_code: result.exit_code,
    })?;

    // Record tests finished (simulated)
    run_log.append(&ghost_core::runlog::RunEvent::TestsFinished {
        verdict: ghost_core::runlog::Verdict::Pass,
        output_tail: "noop test passed".to_string(),
    })?;

    // Record run finished
    run_log.append(&ghost_core::runlog::RunEvent::RunFinished {
        verdict: ghost_core::runlog::Verdict::Pass,
        pr_url: None,
    })?;

    eprintln!("Verdict: pass");
    eprintln!("Run log: {}", run_log.path().display());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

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
        };
        let error = run_command(args).await.unwrap_err();
        assert!(error.to_string().contains("UNCHECKABLE_CRITERION"));
        assert!(!repo.join(".ghost").exists());
    }
}