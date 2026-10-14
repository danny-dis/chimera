// runlog.rs — Append-only, event-sourced run record (Phase 1 lineage, minimal).
// One JSONL file per run. Every line is a RunEvent. The factory's truth.

use crate::ids::{JobId, TaskId};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Verdict of a verification stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Pass,
    Fail,
    Escalated,
}

/// Static investigation outcome; never a reconstruction or runtime-equivalence verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvestigationState {
    Complete,
    Failed,
    Cancelled,
    /// Provider returned an error and its terminal manifest was not published.
    PublicationFailed,
}

/// A retained, hash-bound file beside a Factory investigation run log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvestigationArtifact {
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

/// The factory lifecycle events for one run (the vertical slice subset).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RunEvent {
    RunCreated {
        job_id: JobId,
        spec_summary: String,
    },
    InvestigationStarted {
        target: String,
        evidence_dir: String,
    },
    InvestigationFinished {
        state: InvestigationState,
        evidence_id: Option<String>,
        artifacts: Vec<InvestigationArtifact>,
        error: Option<String>,
    },
    WorktreeCreated {
        path: String,
        base_branch: String,
    },
    WorkerSpawned {
        task_id: TaskId,
        runtime: String,
        attempt: u32,
    },
    WorkerEvent {
        attempt: u32,
        event: crate::worker::WorkerEvent,
    },
    WorkerFinished {
        attempt: u32,
        exit_code: i32,
    },
    DiffCaptured {
        bytes: usize,
        files_changed: usize,
    },
    TestsStarted {
        command: String,
    },
    TestsFinished {
        verdict: Verdict,
        output_tail: String,
    },
    RepairScheduled {
        attempt: u32,
        reason: String,
    },
    Escalated {
        reason: String,
    },
    RunFinished {
        verdict: Verdict,
        pr_url: Option<String>,
    },
}

/// Append-only run log.
#[derive(Debug, Clone)]
pub struct RunLog {
    path: PathBuf,
}

impl RunLog {
    /// Create (or open) the run log for a job.
    pub fn new(dir: impl AsRef<Path>, job_id: &JobId) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir.as_ref())?;
        let path = std::path::absolute(dir.as_ref())?.join(format!("{}.jsonl", job_id));
        Ok(Self { path })
    }

    pub fn create_new(dir: impl AsRef<Path>, job_id: &JobId) -> std::io::Result<Self> {
        let log = Self::new(dir, job_id)?;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&log.path)?
            .sync_all()?;
        Ok(log)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append one event. Fails loudly — a run record that can't be written
    /// must stop the factory, never continue silently.
    pub fn append(&self, event: &RunEvent) -> std::io::Result<()> {
        let mut line = serde_json::to_string(event)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        line.push('\n');
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        f.write_all(line.as_bytes())
    }

    /// Replay the entire run from the JSONL alone.
    /// Missing file = empty history (a fresh run).
    pub fn replay(&self) -> std::io::Result<Vec<RunEvent>> {
        let content = match std::fs::read_to_string(&self.path) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut events = Vec::new();
        for (i, line) in content.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str(line) {
                Ok(ev) => events.push(ev),
                Err(e) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("run log line {} corrupt: {}", i + 1, e),
                    ))
                }
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_and_replay_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let job = JobId::new();
        let log = RunLog::new(dir.path(), &job).unwrap();

        log.append(&RunEvent::RunCreated {
            job_id: job,
            spec_summary: "add hello fn".into(),
        })
        .unwrap();
        log.append(&RunEvent::WorktreeCreated {
            path: "/tmp/x".into(),
            base_branch: "main".into(),
        })
        .unwrap();
        log.append(&RunEvent::TestsFinished {
            verdict: Verdict::Pass,
            output_tail: "ok. 3 passed".into(),
        })
        .unwrap();

        let events = log.replay().unwrap();
        assert_eq!(events.len(), 3);
        assert!(matches!(events[0], RunEvent::RunCreated { .. }));
        assert!(matches!(
            events[2],
            RunEvent::TestsFinished {
                verdict: Verdict::Pass,
                ..
            }
        ));
    }

    #[test]
    fn replay_empty_log() {
        let dir = tempfile::tempdir().unwrap();
        let job = JobId::new();
        let log = RunLog::new(dir.path(), &job).unwrap();
        assert_eq!(log.replay().unwrap().len(), 0);
    }
}
