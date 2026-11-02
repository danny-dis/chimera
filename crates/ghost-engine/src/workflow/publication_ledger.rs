//! Durable publication evidence, not execution authority. Callers MUST hold the
//! native Journal execution authority and exact-attempt fence. Loading Running
//! never permits replay; the controller must reconcile it as Unknown.
//! Path checks are not atomic against hostile writers. No cross-process ABA,
//! historical rollback or full power-loss durability guarantee is claimed.
use ghost_core::{
    error::{Error, Result},
    ids::JobId,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    fs::{File, Metadata, OpenOptions},
    io::Read,
    path::{Component, Path, PathBuf},
};

const MAX_LEDGER: u64 = 64 * 1024;
pub(super) type Publisher = fn(&Path, &[u8]) -> Result<()>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FilePin {
    pub(super) path: PathBuf,
    pub(super) sha256: String,
    pub(super) byte_len: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Outcome {
    Pending,
    Running { attempt: JobId },
    Accepted { attempt: JobId, receipt: FilePin },
    Unknown { attempt: JobId, reason: String },
}

impl<'de> Deserialize<'de> for Outcome {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        // Serde's internally tagged unit variants ignore extra fields even with
        // deny_unknown_fields. An empty struct variant enforces Pending's shape.
        #[derive(Deserialize)]
        #[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
        enum Wire {
            Pending {},
            Running { attempt: JobId },
            Accepted { attempt: JobId, receipt: FilePin },
            Unknown { attempt: JobId, reason: String },
        }
        Ok(match Wire::deserialize(deserializer)? {
            Wire::Pending {} => Self::Pending,
            Wire::Running { attempt } => Self::Running { attempt },
            Wire::Accepted { attempt, receipt } => Self::Accepted { attempt, receipt },
            Wire::Unknown { attempt, reason } => Self::Unknown { attempt, reason },
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    schema_version: u32,
    fingerprint: String,
    outcome: Outcome,
}

pub(super) struct Ledger {
    path: PathBuf,
    snapshot: Snapshot,
    expected_bytes: Vec<u8>,
    poisoned: Cell<bool>,
    publish: Publisher,
}

impl Ledger {
    /// Reserves the path exclusively before publishing. Failure leaves evidence,
    /// possibly an empty reservation; it must never be automatically re-created.
    pub(super) fn create_new(path: &Path, fingerprint: &str, publish: Publisher) -> Result<Self> {
        hex_digest(fingerprint)?;
        let path = absolute(path)?;
        check_paths(&path, true)?;
        let snapshot = Snapshot {
            schema_version: 1,
            fingerprint: fingerprint.into(),
            outcome: Outcome::Pending,
        };
        let expected_bytes = serde_json::to_vec(&snapshot)?;
        drop(
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?,
        );
        publish(&path, &expected_bytes)?;
        let ledger = Self {
            path,
            snapshot,
            expected_bytes,
            poisoned: Cell::new(false),
            publish,
        };
        ledger.ensure_unchanged()?;
        Ok(ledger)
    }

    /// Never creates or repairs a missing, malformed or differently bound file.
    /// Publisher must durably publish exact bytes before acknowledging success.
    pub(super) fn open_existing(
        path: &Path,
        fingerprint: &str,
        publish: Publisher,
    ) -> Result<Self> {
        hex_digest(fingerprint)?;
        let path = absolute(path)?;
        let (snapshot, expected_bytes) = read_validated(&path, fingerprint)?;
        Ok(Self {
            path,
            snapshot,
            expected_bytes,
            poisoned: Cell::new(false),
            publish,
        })
    }

    /// Last acknowledged outcome; it is not authority if ensure_unchanged fails.
    pub(super) fn outcome(&self) -> &Outcome {
        &self.snapshot.outcome
    }

    pub(super) fn ensure_unchanged(&self) -> Result<()> {
        if self.poisoned.get() {
            return Err(invalid("publication ledger is poisoned"));
        }
        let result = (|| {
            let (_, bytes) = read_validated(&self.path, &self.snapshot.fingerprint)?;
            if bytes != self.expected_bytes {
                return Err(invalid("publication ledger snapshot drift"));
            }
            Ok(())
        })();
        if result.is_err() {
            self.poisoned.set(true);
        }
        result
    }

    pub(super) fn begin(&mut self, attempt: JobId) -> Result<()> {
        self.ensure_unchanged()?;
        if self.snapshot.outcome != Outcome::Pending {
            return Err(invalid("publication is not pending; replay refused"));
        }
        self.persist(Outcome::Running { attempt })
    }

    pub(super) fn accept(&mut self, attempt: JobId, receipt: FilePin) -> Result<()> {
        self.running(attempt)?;
        verify_receipt(&receipt, self.path.parent().unwrap())?;
        self.persist(Outcome::Accepted { attempt, receipt })
    }

    pub(super) fn unknown(&mut self, attempt: JobId, reason: &str) -> Result<()> {
        self.running(attempt)?;
        if reason.len() > 4096 {
            return Err(invalid("publication reason exceeds 4096 bytes"));
        }
        self.persist(Outcome::Unknown {
            attempt,
            reason: reason.into(),
        })
    }

    fn running(&self, attempt: JobId) -> Result<()> {
        self.ensure_unchanged()?;
        if self.snapshot.outcome != (Outcome::Running { attempt }) {
            return Err(invalid("publication requires the exact running attempt"));
        }
        Ok(())
    }

    fn persist(&mut self, outcome: Outcome) -> Result<()> {
        let mut next = self.snapshot.clone();
        next.outcome = outcome;
        self.poisoned.set(true);
        let bytes = serde_json::to_vec(&next)?;
        if bytes.len() as u64 > MAX_LEDGER {
            return Err(invalid("publication ledger exceeds 64 KiB"));
        }
        (self.publish)(&self.path, &bytes)?;
        let (_, actual) = read_validated(&self.path, &next.fingerprint)?;
        if actual != bytes {
            return Err(invalid("publication acknowledgement bytes mismatch"));
        }
        self.snapshot = next;
        self.expected_bytes = bytes;
        self.poisoned.set(false);
        Ok(())
    }
}

fn invalid(message: &str) -> Error {
    Error::Configuration(message.into())
}

fn hex_digest(value: &str) -> Result<()> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(invalid("expected a bare 64-character lowercase SHA-256"));
    }
    Ok(())
}

fn read_validated(path: &Path, fingerprint: &str) -> Result<(Snapshot, Vec<u8>)> {
    let bytes = bounded_read(path, MAX_LEDGER)?;
    let value: serde_json::Value = serde_json::from_slice(&bytes)?;
    if !value.is_object()
        || !value["outcome"].is_object()
        || (value["outcome"]["status"] == "accepted" && !value["outcome"]["receipt"].is_object())
    {
        return Err(invalid("publication ledger requires JSON objects"));
    }
    // Decode original bytes so the shape prepass cannot hide duplicate keys.
    let snapshot: Snapshot = serde_json::from_slice(&bytes)?;
    hex_digest(&snapshot.fingerprint)?;
    if snapshot.schema_version != 1 || snapshot.fingerprint != fingerprint {
        return Err(invalid("publication ledger schema or binding mismatch"));
    }
    match &snapshot.outcome {
        Outcome::Accepted { receipt, .. } => verify_receipt(receipt, path.parent().unwrap())?,
        Outcome::Unknown { reason, .. } if reason.len() > 4096 => {
            return Err(invalid("publication reason exceeds 4096 bytes"));
        }
        _ => {}
    }
    Ok((snapshot, bytes))
}

fn verify_receipt(pin: &FilePin, root: &Path) -> Result<()> {
    hex_digest(&pin.sha256)?;
    if !pin.path.is_absolute() || pin.byte_len > 1024 * 1024 {
        return Err(invalid(
            "receipt requires an absolute path and at most 1 MiB",
        ));
    }
    let path = absolute(&pin.path)?;
    if !path.starts_with(root) {
        return Err(invalid("receipt escapes controlled ledger root"));
    }
    let bytes = bounded_read(&path, 1024 * 1024)?;
    if bytes.len() as u64 != pin.byte_len || format!("{:x}", Sha256::digest(&bytes)) != pin.sha256 {
        return Err(invalid("publication receipt length or SHA-256 mismatch"));
    }
    Ok(())
}

fn bounded_read(path: &Path, maximum: u64) -> Result<Vec<u8>> {
    check_paths(path, false)?;
    let mut bytes = Vec::new();
    File::open(path)?
        .take(maximum + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > maximum {
        return Err(invalid("publication file exceeds byte cap"));
    }
    Ok(bytes)
}

fn absolute(path: &Path) -> Result<PathBuf> {
    if path.file_name().is_none() || path.components().any(|p| matches!(p, Component::ParentDir)) {
        return Err(invalid(
            "publication path must name a file without parent traversal",
        ));
    }
    Ok(std::path::absolute(path)?)
}

fn redirected(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    metadata.file_type().is_symlink()
}

fn check_paths(path: &Path, allow_missing: bool) -> Result<()> {
    for parent in path.ancestors().skip(1) {
        let metadata = std::fs::symlink_metadata(parent)?;
        if redirected(&metadata) || !metadata.is_dir() {
            return Err(invalid(
                "publication parent must be a non-redirected directory",
            ));
        }
    }
    match std::fs::symlink_metadata(path) {
        Ok(m) if redirected(&m) || !m.is_file() => Err(invalid(
            "publication path must be a non-redirected regular file",
        )),
        Ok(_) => Ok(()),
        Err(e) if allow_missing && e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}
