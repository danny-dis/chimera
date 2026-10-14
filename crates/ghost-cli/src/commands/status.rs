// status.rs — `ghost status` command

use clap::Args;
use ghost_core::{
    ids::JobId,
    runlog::{RunEvent, RunLog},
};
use std::path::PathBuf;
use tokio::fs;

#[derive(Args)]
pub struct StatusArgs {
    /// Path to the repository (default: current directory)
    #[arg(short, long, default_value = ".")]
    pub repo: PathBuf,
}

/// Information about a single run for display
#[derive(Debug)]
pub struct RunStatus {
    pub run_id: String,
    pub verdict: String,
    pub spec_summary: String,
    pub pr_url: Option<String>,
}

/// Get the verdict from a run's events
fn get_verdict_from_events(events: &[RunEvent]) -> String {
    // Look for the last terminal event
    for event in events.iter().rev() {
        match event {
            RunEvent::InvestigationFinished { state, .. } => {
                use ghost_core::runlog::InvestigationState;
                return match state {
                    InvestigationState::Complete => "inspected",
                    InvestigationState::Failed => "inspection-failed",
                    InvestigationState::Cancelled => "cancelled",
                    InvestigationState::PublicationFailed => "publication-failed",
                }
                .to_string();
            }
            RunEvent::RunFinished { verdict, .. } => {
                return format!("{:?}", verdict).to_lowercase();
            }
            RunEvent::Escalated { .. } => {
                return "escalated".to_string();
            }
            _ => {}
        }
    }
    "in-progress".to_string()
}

/// Get the spec summary from RunCreated event
fn get_spec_summary(events: &[RunEvent]) -> String {
    for event in events {
        if let RunEvent::RunCreated { spec_summary, .. } = event {
            return spec_summary.clone();
        }
    }
    "unknown".to_string()
}

/// Get PR URL from RunFinished event
fn get_pr_url(events: &[RunEvent]) -> Option<String> {
    for event in events.iter().rev() {
        if let RunEvent::RunFinished { pr_url, .. } = event {
            return pr_url.clone();
        }
    }
    None
}

pub async fn status_command(args: StatusArgs) -> anyhow::Result<()> {
    let runs_dir = args.repo.join(".ghost").join("runs");

    if !runs_dir.exists() {
        println!("No runs found.");
        return Ok(());
    }

    let mut entries = fs::read_dir(&runs_dir).await?;
    let mut runs = Vec::new();

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("jsonl") {
            if let Some(file_name) = path.file_stem().and_then(|s| s.to_str()) {
                // Try to parse as JobId
                if let Ok(job_id) = file_name.parse::<JobId>() {
                    let run_log = RunLog::new(&runs_dir, &job_id)?;
                    let events = run_log.replay()?;

                    let run_id_short = &file_name[..8.min(file_name.len())];
                    let verdict = get_verdict_from_events(&events);
                    let spec_summary = get_spec_summary(&events);
                    let pr_url = get_pr_url(&events);

                    runs.push(RunStatus {
                        run_id: run_id_short.to_string(),
                        verdict,
                        spec_summary,
                        pr_url,
                    });
                }
            }
        }
    }

    if runs.is_empty() {
        println!("No runs found.");
        return Ok(());
    }

    // Sort by run_id (which includes timestamp in UUID v4)
    runs.sort_by(|a, b| a.run_id.cmp(&b.run_id));

    // Print table
    println!("{:<10} {:<12} {:<50} PR URL", "RUN ID", "VERDICT", "SPEC");
    println!("{:-<10} {:-<12} {:-<50} {:-<30}", "", "", "", "");
    for run in runs {
        let pr_display = run.pr_url.unwrap_or_else(|| "-".to_string());
        let spec_truncated = if run.spec_summary.len() > 48 {
            format!("{}..", &run.spec_summary[..46])
        } else {
            run.spec_summary
        };
        println!(
            "{:<10} {:<12} {:<50} {}",
            run.run_id, run.verdict, spec_truncated, pr_display
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::{
        ids::JobId,
        runlog::{RunEvent, RunLog, Verdict},
    };
    use tempfile::tempdir;

    #[tokio::test]
    async fn status_shows_verdict_from_run_finished() {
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
            .append(&RunEvent::RunFinished {
                verdict: Verdict::Pass,
                pr_url: Some("https://github.com/test/pr/1".into()),
            })
            .unwrap();

        let events = run_log.replay().unwrap();
        let verdict = get_verdict_from_events(&events);
        assert_eq!(verdict, "pass");

        let spec = get_spec_summary(&events);
        assert_eq!(spec, "add hello fn");

        let pr = get_pr_url(&events);
        assert_eq!(pr, Some("https://github.com/test/pr/1".into()));
    }

    #[tokio::test]
    async fn status_shows_in_progress_when_no_terminal_event() {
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

        let events = run_log.replay().unwrap();
        let verdict = get_verdict_from_events(&events);
        assert_eq!(verdict, "in-progress");
    }

    #[tokio::test]
    async fn status_shows_escalated() {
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
            .append(&RunEvent::Escalated {
                reason: "max retries exceeded".into(),
            })
            .unwrap();

        let events = run_log.replay().unwrap();
        let verdict = get_verdict_from_events(&events);
        assert_eq!(verdict, "escalated");
    }
}
