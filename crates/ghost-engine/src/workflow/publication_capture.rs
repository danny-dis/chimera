//! Bounded execution of the trusted publication helper, not publication authority.
//! The caller interprets raw receipts and owns all ledger/marker transitions.
use super::{completion_policy::PublicationPolicy, publication_ledger::FilePin};
use ghost_core::error::{Error, Result};
use ghost_process::{capture, CaptureReceipt, EvidenceSink, MemorySink, OutputLimits, Stream};
use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    path::Path,
    time::Duration,
};
use tokio::{process::Command, sync::watch};

const STDOUT_LIMIT: usize = 64 * 1024;
const STDERR_LIMIT: usize = 1024 * 1024;
const ALLOWED_ENV: &[&str] = &[
    "PATH",
    "PATHEXT",
    "SYSTEMROOT",
    "WINDIR",
    "COMSPEC",
    "HOME",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "PROCESSOR_ARCHITECTURE",
    "NUMBER_OF_PROCESSORS",
];

/// A qualification pin selects read-only verification; absence selects publication.
/// Failed captures remain raw receipts. Pin drift returns an error, leaving any
/// already written publish streams in place. This is not hostile-code isolation.
pub(super) async fn invoke(
    policy: &PublicationPolicy,
    request_path: &Path,
    fingerprint: &str,
    attempt_dir: &Path,
    qualification: Option<&FilePin>,
) -> Result<CaptureReceipt> {
    if !policy.args.is_empty() {
        return Err(Error::Validation(
            "publication helper uses a fixed CLI; policy args must be empty".into(),
        ));
    }
    if fingerprint.len() != 64
        || !fingerprint
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(Error::Validation(
            "publication request requires exact lowercase SHA-256".into(),
        ));
    }
    policy.ensure_unchanged()?;
    let mut command = Command::new(&policy.program.path);
    command
        .arg("-I")
        .arg("-B")
        .arg(&policy.script.path)
        .arg("--operation")
        .arg(if qualification.is_some() {
            "verify"
        } else {
            "publish"
        })
        .arg("--request")
        .arg(request_path)
        .arg("--request-sha256")
        .arg(fingerprint);
    if let Some(pin) = qualification {
        command
            .arg("--qualification-pin")
            .arg(serde_json::to_string(pin)?);
    }
    let script_dir = policy.script.path.parent().ok_or_else(|| {
        Error::Validation("publication script requires a parent directory".into())
    })?;
    command.current_dir(script_dir).env_clear();
    for key in ALLOWED_ENV {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    command
        .env("TEMP", attempt_dir)
        .env("TMP", attempt_dir)
        .env("TMPDIR", attempt_dir)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("GH_PROMPT_DISABLED", "1");
    let mut sink: Box<dyn EvidenceSink> = if qualification.is_some() {
        Box::new(MemorySink::default())
    } else {
        Box::new(PublishSink::create_new(attempt_dir)?)
    };
    let (_cancel, receiver) = watch::channel(false);
    let receipt = capture(
        &mut command,
        Duration::from_secs(policy.timeout_secs),
        OutputLimits {
            stdout_bytes: STDOUT_LIMIT,
            stderr_bytes: STDERR_LIMIT,
        },
        receiver,
        sink.as_mut(),
    )
    .await;
    if qualification.is_none() {
        super::publication_receipt::record_capture(attempt_dir, &receipt)?;
    }
    policy.ensure_unchanged()?;
    Ok(receipt)
}

struct PublishSink {
    stdout: File,
    stderr: File,
}

impl PublishSink {
    fn create_new(attempt_dir: &Path) -> io::Result<Self> {
        let open = |name| {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(attempt_dir.join(name))
        };
        // Leave every exclusive reservation intact, including partial setup failure.
        let stdout = open("helper.stdout")?;
        let stderr = open("helper.stderr")?;
        Ok(Self { stdout, stderr })
    }
}

impl EvidenceSink for PublishSink {
    fn write_chunk(&mut self, stream: Stream, bytes: &[u8]) -> io::Result<()> {
        let file = match stream {
            Stream::Stdout => &mut self.stdout,
            Stream::Stderr => &mut self.stderr,
        };
        file.write_all(bytes)?;
        file.sync_data()
    }

    fn finish(&mut self, _: &CaptureReceipt) -> io::Result<()> {
        let stdout = self.stdout.sync_data();
        let stderr = self.stderr.sync_data();
        stdout.and(stderr)
    }
}

#[cfg(all(test, windows))]
#[path = "publication_capture_tests.rs"]
mod tests;
