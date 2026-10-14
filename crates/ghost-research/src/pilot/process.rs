use super::wire::{PilotResult, MAX_BYTES};
use crate::identity::artifact_digest;
use ghost_process::{capture, CaptureReceipt, EvidenceSink, OutputLimits, Stream, Termination};
use ghost_storage::{stage_record, RecordKey};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::sync::watch;

pub fn read_bounded(path: &Path) -> PilotResult<Vec<u8>> {
    let file = File::open(path)?;
    if file.metadata()?.len() > MAX_BYTES as u64 {
        return Err("pilot artifact exceeds four MiB".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err("pilot artifact exceeds four MiB".into());
    }
    Ok(bytes)
}

pub fn write_new(path: &Path, bytes: &[u8]) -> PilotResult<()> {
    if bytes.len() > MAX_BYTES {
        return Err("pilot artifact exceeds four MiB".into());
    }
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

pub fn write_record(root: &Path, key: &str, value: &serde_json::Value) -> PilotResult<()> {
    let bytes = serde_json::to_vec_pretty(value)?;
    stage_record(root, &RecordKey::parse(key)?, &bytes, MAX_BYTES)?.publish()?;
    Ok(())
}

struct PrefixSink {
    stdout: File,
    stderr: File,
}

impl EvidenceSink for PrefixSink {
    fn write_chunk(&mut self, stream: Stream, bytes: &[u8]) -> std::io::Result<()> {
        let file = match stream {
            Stream::Stdout => &mut self.stdout,
            Stream::Stderr => &mut self.stderr,
        };
        file.write_all(bytes)?;
        file.flush()
    }

    fn finish(&mut self, _: &CaptureReceipt) -> std::io::Result<()> {
        self.stdout.sync_all()?;
        self.stderr.sync_all()
    }
}

pub async fn execute(
    python: &Path,
    script: &Path,
    args: &[PathBuf],
    names: &[&str],
    directory: &Path,
    key: &str,
    deadline: Duration,
) -> PilotResult<()> {
    if args.len() != names.len() {
        return Err("internal command argument mismatch".into());
    }
    let mut command = Command::new(python);
    command
        .arg("-I")
        .arg(script)
        .current_dir(directory)
        .env_clear();
    for name in ["SystemRoot", "WINDIR", "TEMP", "TMP"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    for (name, arg) in names.iter().zip(args) {
        command.arg(name).arg(arg);
    }
    let mut sink = PrefixSink {
        stdout: OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(format!("{key}-stdout.bin")))?,
        stderr: OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(format!("{key}-stderr.bin")))?,
    };
    let (_send, cancel) = watch::channel(false);
    let start = Instant::now();
    let receipt = capture(
        &mut command,
        deadline,
        OutputLimits {
            stdout_bytes: MAX_BYTES,
            stderr_bytes: MAX_BYTES,
        },
        cancel,
        &mut sink,
    )
    .await;
    write_record(
        directory,
        &format!("{key}-process"),
        &serde_json::json!({
            "schema_version":1,"python":python,"script":script,"args":args,"argument_names":names,
            "process_id":receipt.process_id,"elapsed_ms":start.elapsed().as_millis(),
            "termination":format!("{:?}",receipt.termination),"exit_code":receipt.status.and_then(|s|s.code()),
            "stdout":{"retained_digest":artifact_digest(&receipt.stdout.prefix),"retained_bytes":receipt.stdout.prefix.len(),"observed_bytes":receipt.stdout.observed_bytes,"total_bytes":receipt.stdout.total_bytes,"complete":receipt.stdout.complete},
            "stderr":{"retained_digest":artifact_digest(&receipt.stderr.prefix),"retained_bytes":receipt.stderr.prefix.len(),"observed_bytes":receipt.stderr.observed_bytes,"total_bytes":receipt.stderr.total_bytes,"complete":receipt.stderr.complete},
            "error":receipt.error.as_ref().map(ToString::to_string),"sink_error":receipt.sink_error.as_ref().map(ToString::to_string),"cleanup_error":receipt.cleanup_error.as_ref().map(ToString::to_string)
        }),
    )?;
    if receipt.termination != Termination::Exited
        || !receipt.status.is_some_and(|s| s.success())
        || !receipt.stdout.complete
        || !receipt.stderr.complete
        || receipt.sink_error.is_some()
        || receipt.cleanup_error.is_some()
    {
        return Err(format!(
            "{key} workload failed; retained process receipt and bounded prefixes"
        )
        .into());
    }
    Ok(())
}
