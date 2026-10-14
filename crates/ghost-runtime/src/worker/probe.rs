//! Explicit, cooperative custom-protocol conformance, not cached agent readiness.
use super::custom::CustomOutputLimits;
use super::{CustomRuntime, WorkerRuntime};
use ghost_core::ids::{JobId, TaskId};
use ghost_core::worker::{NodeBudgets, PermissionSet, RuntimeId, WorkerRequest};
use serde::Serialize;
use std::collections::HashMap;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

const OUTPUT_LIMIT: usize = 64 * 1024;

pub struct ProbeOptions {
    pub allow_execution: bool,
    pub program: PathBuf,
    pub args: Vec<String>,
    pub root: PathBuf,
    pub deadline_secs: u64,
}

#[derive(Debug, Serialize)]
pub struct ProbeReport {
    pub schema_version: u32,
    pub scope: &'static str,
    pub conformance_passed: bool,
    pub readiness: &'static str,
    pub workspace: PathBuf,
    pub event_log: PathBuf,
    pub exit_code: Option<i32>,
    pub failure: Option<&'static str>,
}

fn local_absolute(path: &Path) -> bool {
    let text = path.as_os_str().to_string_lossy();
    path.is_absolute() && !text.starts_with("\\\\") && !text.starts_with("//")
}

fn bounded_regular_file(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let metadata = std::fs::symlink_metadata(path)?;
    if !metadata.file_type().is_file() || metadata.len() > limit as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid probe evidence",
        ));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "probe evidence too large",
        ));
    }
    Ok(bytes)
}

/// Runs only an operator-approved executable, never a discovery candidate automatically.
/// Output/workspace evidence is cooperative and does not attest adversarial execution history.
/// Cancelling/dropping this future uses CustomRuntime's existing process-tree guard.
pub async fn probe_custom_worker(options: ProbeOptions) -> io::Result<ProbeReport> {
    let invalid = |message| io::Error::new(io::ErrorKind::InvalidInput, message);
    if !options.allow_execution {
        return Err(invalid(
            "probe requires explicit --allow-execution for trusted local code",
        ));
    }
    if !(1..=300).contains(&options.deadline_secs)
        || options.args.len() > 32
        || options.args.iter().map(String::len).sum::<usize>() > 8192
    {
        return Err(invalid("probe input limits exceeded"));
    }
    if !local_absolute(&options.program) || !local_absolute(&options.root) {
        return Err(invalid(
            "probe requires absolute local program and root paths",
        ));
    }
    #[cfg(windows)]
    if !options
        .program
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return Err(invalid("approve a native .exe interpreter explicitly; shell wrappers are not launched implicitly"));
    }
    if !options.program.is_file() || !options.root.is_dir() {
        return Err(invalid(
            "probe program must be a file and root must be an existing directory",
        ));
    }
    let program = options.program.canonicalize()?;
    let root = options.root.canonicalize()?;
    let job_id = JobId::new();
    let task_id = TaskId::new();
    let workspace = root.join(format!("ghost-probe-{job_id}"));
    std::fs::create_dir(&workspace)?;
    let challenge = format!("ghost-probe-{task_id}\n");
    std::fs::write(workspace.join("ghost-probe-input.txt"), &challenge)?;
    let mut report = ProbeReport {
        schema_version: 1,
        scope: "trusted_local_custom_protocol",
        conformance_passed: false,
        readiness: "unqualified",
        workspace: workspace.clone(),
        event_log: std::env::temp_dir().join(format!("ghost-{job_id}-{task_id}.ndjson")),
        exit_code: None,
        failure: None,
    };
    let runtime = CustomRuntime::with_output_limits(
        HashMap::from([(
            "probe".into(),
            (program.to_string_lossy().into_owned(), options.args),
        )]),
        CustomOutputLimits {
            stdout_bytes: OUTPUT_LIMIT,
            stderr_bytes: OUTPUT_LIMIT,
            line_bytes: 16 * 1024,
            event_log_bytes: OUTPUT_LIMIT,
        },
    );
    let request = WorkerRequest {
        task_id,
        job_id,
        workspace: workspace.clone(),
        prompt: "In the provided workspace, use a file/tool operation to read ghost-probe-input.txt and write its exact bytes to ghost-probe-output.txt. Do not change the input. Emit a normalized tool_call event, then a nonempty final event as the last stdout record. This is a disposable trusted-local conformance task.".into(),
        runtime: RuntimeId::Custom("probe".into()),
        model: None,
        permissions: PermissionSet::default(),
        budgets: NodeBudgets { wall_clock_secs: options.deadline_secs, stall_timeout_secs: options.deadline_secs, max_retries: 0 },
        env: HashMap::new(),
    };
    let (future, _handle) = runtime.spawn(request);
    let result =
        match tokio::time::timeout(Duration::from_secs(options.deadline_secs), future).await {
            Err(_) => {
                report.failure = Some("deadline_exceeded");
                return Ok(report);
            }
            Ok(Err(_)) => {
                report.failure = Some("execution_failed");
                return Ok(report);
            }
            Ok(Ok(result)) => result,
        };
    report.exit_code = Some(result.exit_code);
    if result.exit_code != 0 {
        report.failure = Some("process_nonzero");
    } else if bounded_regular_file(&workspace.join("ghost-probe-input.txt"), 256)
        .ok()
        .as_deref()
        != Some(challenge.as_bytes())
    {
        report.failure = Some("input_changed");
    } else if bounded_regular_file(&workspace.join("ghost-probe-output.txt"), 256)
        .ok()
        .as_deref()
        != Some(challenge.as_bytes())
    {
        report.failure = Some("artifact_mismatch");
    } else {
        let log = match bounded_regular_file(&report.event_log, OUTPUT_LIMIT) {
            Ok(log) => log,
            Err(_) => {
                report.failure = Some("event_evidence_invalid");
                return Ok(report);
            }
        };
        let mut tool_seen = false;
        let mut final_seen = false;
        for record in log.split_inclusive(|byte| *byte == b'\n') {
            let line = record.strip_suffix(b"\n").unwrap_or(record);
            let value: serde_json::Value = match serde_json::from_slice(line) {
                Ok(value) => value,
                Err(_) => {
                    report.failure = Some("protocol_invalid");
                    break;
                }
            };
            if final_seen {
                report.failure = Some("protocol_invalid");
                break;
            }
            match value.get("type").and_then(|value| value.as_str()) {
                Some("final") => {
                    final_seen = value
                        .get("message")
                        .and_then(|v| v.as_str())
                        .is_some_and(|message| !message.trim().is_empty());
                    if !final_seen {
                        report.failure = Some("protocol_invalid");
                        break;
                    }
                }
                Some(
                    kind @ ("tool_call" | "started" | "message" | "usage" | "error" | "finished"),
                ) => {
                    let event = serde_json::from_slice::<ghost_core::worker::WorkerEvent>(line);
                    match event {
                        Ok(ghost_core::worker::WorkerEvent::ToolCall { tool, summary })
                            if !tool.trim().is_empty() && !summary.trim().is_empty() =>
                        {
                            tool_seen = true
                        }
                        Ok(ghost_core::worker::WorkerEvent::Error { .. }) | Err(_) => {
                            report.failure = Some("protocol_invalid");
                            break;
                        }
                        Ok(ghost_core::worker::WorkerEvent::Finished { exit_code })
                            if exit_code != 0 =>
                        {
                            report.failure = Some("protocol_invalid");
                            break;
                        }
                        Ok(_) if kind == "tool_call" => {
                            report.failure = Some("protocol_invalid");
                            break;
                        }
                        Ok(_) => {}
                    }
                }
                Some(_) => {}
                None => {
                    report.failure = Some("protocol_invalid");
                    break;
                }
            }
        }
        if report.failure.is_none() && !tool_seen {
            report.failure = Some("tool_evidence_missing");
        }
        if report.failure.is_none() && !final_seen {
            report.failure = Some("final_missing");
        }
    }
    report.conformance_passed = report.failure.is_none();
    Ok(report)
}
