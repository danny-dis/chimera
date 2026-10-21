// show.rs — `ghost show` command

use clap::Args;
use ghost_core::{
    ids::JobId,
    runlog::{RunEvent, RunLog},
};
use std::path::PathBuf;
use tokio::fs;

#[derive(Args)]
pub struct ShowArgs {
    /// Run ID prefix (first 8+ characters)
    pub id: String,
    /// Path to the repository (default: current directory)
    #[arg(short, long, default_value = ".")]
    pub repo: PathBuf,
}

/// Format an event for human-readable output
fn format_event(index: usize, event: &RunEvent) -> String {
    let kind = match event {
        RunEvent::RunCreated { spec_summary, .. } => {
            format!("run_created spec=\"{}\"", spec_summary)
        }
        RunEvent::InvestigationStarted {
            target,
            evidence_dir,
        } => format!(
            "investigation_started target={} evidence={}",
            target, evidence_dir
        ),
        RunEvent::InvestigationFinished {
            state,
            evidence_id,
            artifacts,
            error,
        } => {
            let refs = artifacts
                .iter()
                .map(|a| format!("{}:{}:{}", a.name, a.bytes, a.sha256))
                .collect::<Vec<_>>()
                .join(",");
            format!("investigation_finished state={:?} evidence_id={} artifacts=[{}] runtime_verified=false error={}",
                state, evidence_id.as_deref().unwrap_or("unknown"), refs, error.as_deref().unwrap_or("none"))
        }
        RunEvent::WorktreeCreated { path, base_branch } => {
            format!("worktree_created path={} base_branch={}", path, base_branch)
        }
        RunEvent::WorkerSpawned {
            task_id,
            runtime,
            attempt,
        } => format!(
            "worker_spawned task={} runtime={} attempt={}",
            task_id, runtime, attempt
        ),
        RunEvent::WorkerEvent { attempt, event } => format!(
            "worker_event attempt={} type={}",
            attempt,
            event_type(event)
        ),
        RunEvent::WorkerFinished { attempt, exit_code } => format!(
            "worker_finished attempt={} exit_code={}",
            attempt, exit_code
        ),
        RunEvent::DiffCaptured {
            bytes,
            files_changed,
        } => format!("diff_captured bytes={} files={}", bytes, files_changed),
        RunEvent::TestsStarted { command } => format!("tests_started cmd=\"{}\"", command),
        RunEvent::TestsFinished {
            verdict,
            output_tail,
        } => format!(
            "tests_finished verdict={:?} output=\"{}\"",
            verdict, output_tail
        ),
        RunEvent::RepairScheduled { attempt, reason } => {
            format!("repair_scheduled attempt={} reason=\"{}\"", attempt, reason)
        }
        RunEvent::Escalated { reason } => format!("escalated reason=\"{}\"", reason),
        RunEvent::RunFinished { verdict, pr_url } => {
            let pr = pr_url
                .as_ref()
                .map(|u| format!(" pr={}", u))
                .unwrap_or_default();
            format!("run_finished verdict={:?}{}", verdict, pr)
        }
    };
    format!("[{}] {}", index + 1, kind)
}

fn event_type(event: &ghost_core::worker::WorkerEvent) -> &'static str {
    match event {
        ghost_core::worker::WorkerEvent::Started { .. } => "started",
        ghost_core::worker::WorkerEvent::ToolCall { .. } => "tool_call",
        ghost_core::worker::WorkerEvent::Message { .. } => "message",
        ghost_core::worker::WorkerEvent::Usage { .. } => "usage",
        ghost_core::worker::WorkerEvent::Error { .. } => "error",
        ghost_core::worker::WorkerEvent::Finished { .. } => "finished",
    }
}

pub async fn show_command(args: ShowArgs) -> anyhow::Result<()> {
    let runs_dir = args.repo.join(".ghost").join("runs");

    if !runs_dir.exists() {
        anyhow::bail!("No runs directory found at {}", runs_dir.display());
    }

    // Find the run log matching the ID prefix
    let mut entries = fs::read_dir(&runs_dir).await?;
    let mut matched_log: Option<RunLog> = None;
    let mut matched_job_id: Option<JobId> = None;

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("jsonl") {
            if let Some(file_name) = path.file_stem().and_then(|s| s.to_str()) {
                if file_name.starts_with(&args.id) {
                    if let Ok(job_id) = file_name.parse::<JobId>() {
                        matched_log = Some(RunLog::new(&runs_dir, &job_id)?);
                        matched_job_id = Some(job_id);
                        break;
                    }
                }
            }
        }
    }

    let run_log = matched_log
        .ok_or_else(|| anyhow::anyhow!("No run found matching ID prefix: {}", args.id))?;
    let job_id = matched_job_id.unwrap();

    println!("Run: {}", job_id);
    println!("Log: {}", run_log.path().display());
    println!();

    let events = run_log.replay()?;
    for (i, event) in events.iter().enumerate() {
        println!("{}", format_event(i, event));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::{
        ids::JobId,
        runlog::{RunEvent, RunLog, Verdict},
        worker::WorkerEvent,
    };
    use tempfile::tempdir;

    #[tokio::test]
    async fn show_prints_timeline() {
        let dir = tempdir().unwrap();
        let job_id = JobId::new();
        let run_log = RunLog::new(dir.path(), &job_id).unwrap();

        run_log
            .append(&RunEvent::RunCreated {
                job_id,
                spec_summary: "add hello fn".into(),
            })
            .unwrap();
        run_log
            .append(&RunEvent::WorkerSpawned {
                task_id: ghost_core::ids::TaskId::new(),
                runtime: "noop".into(),
                attempt: 1,
            })
            .unwrap();
        run_log
            .append(&RunEvent::WorkerEvent {
                attempt: 1,
                event: WorkerEvent::Message {
                    text: "working".into(),
                },
            })
            .unwrap();
        run_log
            .append(&RunEvent::TestsFinished {
                verdict: Verdict::Pass,
                output_tail: "ok".into(),
            })
            .unwrap();
        run_log
            .append(&RunEvent::RunFinished {
                verdict: Verdict::Pass,
                pr_url: None,
            })
            .unwrap();

        let events = run_log.replay().unwrap();
        assert_eq!(events.len(), 5);

        // Test formatting
        let line0 = format_event(0, &events[0]);
        assert!(line0.contains("run_created"));
        assert!(line0.contains("add hello fn"));

        let line1 = format_event(1, &events[1]);
        assert!(line1.contains("worker_spawned"));
        assert!(line1.contains("noop"));

        let line2 = format_event(2, &events[2]);
        assert!(line2.contains("worker_event"));
        assert!(line2.contains("message"));
    }
}
