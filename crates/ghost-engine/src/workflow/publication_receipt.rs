use super::{
    publication_ledger::FilePin,
    publication_prepare::{file_pin, read, Prepared},
    publication_protocol::{self, Expected, SourceIdentity},
};
use ghost_core::{
    error::{Error, Result},
    ids::JobId,
};
use ghost_process::CaptureReceipt;
use serde::{Deserialize, Serialize};
use std::{fs::OpenOptions, io::Write, path::Path};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaptureFacts {
    schema_version: u32,
    termination: String,
    exit_code: Option<i32>,
    exit_success: bool,
    process_id: Option<u32>,
    stdout_complete: bool,
    stderr_complete: bool,
    stdout_bytes: Option<u64>,
    stderr_bytes: Option<u64>,
    error: Option<String>,
    sink_error: Option<String>,
    cleanup_error: Option<String>,
}
impl CaptureFacts {
    fn valid(&self) -> bool {
        self.schema_version == 1
            && self.termination == "Exited"
            && self.exit_success
            && self.exit_code == Some(0)
            && self.stdout_complete
            && self.stderr_complete
            && self.stdout_bytes.is_some_and(|n| n <= 64 * 1024)
            && self.stderr_bytes.is_some_and(|n| n <= 1024 * 1024)
            && self.error.is_none()
            && self.sink_error.is_none()
            && self.cleanup_error.is_none()
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AcceptedReceipt {
    schema_version: u32,
    attempt: JobId,
    request_sha256: String,
    stdout: FilePin,
    stderr: FilePin,
    capture: FilePin,
    readback: FilePin,
    qualification: FilePin,
}

pub(super) fn record_capture(attempt_dir: &Path, capture: &CaptureReceipt) -> Result<FilePin> {
    let facts = CaptureFacts {
        schema_version: 1,
        termination: format!("{:?}", capture.termination),
        exit_code: capture.status.and_then(|s| s.code()),
        exit_success: capture.status.is_some_and(|s| s.success()),
        process_id: capture.process_id,
        stdout_complete: capture.stdout.complete,
        stderr_complete: capture.stderr.complete,
        stdout_bytes: capture.stdout.total_bytes,
        stderr_bytes: capture.stderr.total_bytes,
        error: capture.error.as_ref().map(ToString::to_string),
        sink_error: capture.sink_error.as_ref().map(ToString::to_string),
        cleanup_error: capture.cleanup_error.as_ref().map(ToString::to_string),
    };
    new_file(
        &attempt_dir.join("helper.capture.json"),
        &serde_json::to_vec(&facts)?,
    )
}

pub(super) fn accept(prepared: &Prepared, capture: FilePin, path: &Path) -> Result<FilePin> {
    let request = prepared.request();
    let packet = AcceptedReceipt {
        schema_version: 1,
        attempt: prepared.attempt(),
        request_sha256: prepared.fingerprint().into(),
        stdout: file_pin(&request.attempt_dir.join("helper.stdout"))?,
        stderr: file_pin(&request.attempt_dir.join("helper.stderr"))?,
        capture,
        readback: file_pin(&request.readback_path)?,
        qualification: file_pin(&request.attempt_dir.join("qualification.json"))?,
    };
    validate(prepared, &packet)?;
    new_file(path, &serde_json::to_vec(&packet)?)
}

pub(super) fn verify(prepared: &Prepared, pin: &FilePin, path: &Path) -> Result<FilePin> {
    let bytes = pinned(pin, path, 1024 * 1024)?;
    let shape: serde_json::Value = serde_json::from_slice(&bytes)?;
    for key in [
        "",
        "/stdout",
        "/stderr",
        "/capture",
        "/readback",
        "/qualification",
    ] {
        if !shape.pointer(key).is_some_and(serde_json::Value::is_object) {
            return Err(invalid(
                "controller receipt boundaries require JSON objects",
            ));
        }
    }
    let packet: AcceptedReceipt = serde_json::from_slice(&bytes)?;
    validate(prepared, &packet)?;
    Ok(packet.qualification)
}

fn validate(prepared: &Prepared, packet: &AcceptedReceipt) -> Result<()> {
    let request = prepared.request();
    if packet.schema_version != 1
        || packet.attempt != prepared.attempt()
        || packet.request_sha256 != prepared.fingerprint()
    {
        return Err(invalid("controller receipt binding differs"));
    }
    let stdout = pinned(
        &packet.stdout,
        &request.attempt_dir.join("helper.stdout"),
        64 * 1024,
    )?;
    let stderr = pinned(
        &packet.stderr,
        &request.attempt_dir.join("helper.stderr"),
        1024 * 1024,
    )?;
    let raw = pinned(
        &packet.capture,
        &request.attempt_dir.join("helper.capture.json"),
        64 * 1024,
    )?;
    if !serde_json::from_slice::<serde_json::Value>(&raw)?.is_object() {
        return Err(invalid("capture receipt requires a JSON object"));
    }
    let capture: CaptureFacts = serde_json::from_slice(&raw)?;
    if !capture.valid()
        || capture.stdout_bytes != Some(stdout.len() as u64)
        || capture.stderr_bytes != Some(stderr.len() as u64)
    {
        return Err(invalid("helper capture did not complete successfully"));
    }
    let readback = pinned(&packet.readback, &request.readback_path, 1024 * 1024)?;
    let accepted = publication_protocol::verify(
        &stdout,
        &readback,
        &Expected {
            source: SourceIdentity {
                repo: request.source.repo.clone(),
                commit: request.source.commit.clone(),
                tree: request.source.tree.clone(),
            },
            target: request.target.clone(),
            ref_name: request.ref_name.clone(),
            readback_path: request.readback_path.clone(),
        },
    )?;
    if accepted.readback != packet.readback {
        return Err(invalid(
            "controller readback pin differs from helper result",
        ));
    }
    pinned(
        &packet.qualification,
        &request.attempt_dir.join("qualification.json"),
        1024 * 1024,
    )?;
    Ok(())
}

fn pinned(pin: &FilePin, path: &Path, cap: u64) -> Result<Vec<u8>> {
    if pin.path.as_os_str() != path.as_os_str() || pin.byte_len > cap || &file_pin(path)? != pin {
        return Err(invalid("original controller evidence pin changed"));
    }
    read(path, cap)
}

pub(super) fn verify_local(
    stdout: &[u8],
    prepared: &Prepared,
    qualification: &FilePin,
) -> Result<()> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Local {
        schema_version: u32,
        passed: bool,
        operation: String,
        source: SourceIdentity,
        qualification: FilePin,
    }
    if stdout.len() > 64 * 1024 {
        return Err(invalid("local verification result exceeds byte cap"));
    }
    let shape: serde_json::Value = serde_json::from_slice(stdout)?;
    for key in ["", "/source", "/qualification"] {
        if !shape.pointer(key).is_some_and(serde_json::Value::is_object) {
            return Err(invalid("local verification boundaries require objects"));
        }
    }
    let value: Local = serde_json::from_slice(stdout)?;
    let source = &prepared.request().source;
    if value.schema_version != 1
        || !value.passed
        || value.operation != "verify"
        || value.source.repo.as_os_str() != source.repo.as_os_str()
        || value.source.commit != source.commit
        || value.source.tree != source.tree
        || value.qualification != *qualification
        || value.qualification.path.as_os_str() != qualification.path.as_os_str()
    {
        return Err(invalid("local verification result binding differs"));
    }
    Ok(())
}

fn new_file(path: &Path, bytes: &[u8]) -> Result<FilePin> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    let pin = file_pin(path)?;
    if read(path, bytes.len() as u64)? != bytes {
        return Err(invalid("new controller evidence bytes differ"));
    }
    Ok(pin)
}
fn invalid(message: &str) -> Error {
    Error::Validation(message.into())
}
