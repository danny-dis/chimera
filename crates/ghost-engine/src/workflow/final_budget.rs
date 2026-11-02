//! Durable worker-call accounting, not raw provider-inference accounting.
//!
//! Callers MUST hold the native Journal execution authority for this state root
//! and obey its attempt/recovery fences. Loading a ledger is not permission to
//! execute or replay. Share ONE Mutex<Ledger> across initial, retry and corrective
//! calls. No cross-process ABA, hostile path-replacement or historical rollback
//! protection is claimed; the snapshot comparison fences this object's lifetime.
use super::{journal, FinalCorrectionLimits};
use crate::slice::runner::SliceWorker;
use async_trait::async_trait;
use ghost_core::{
    error::{Error, Result},
    ids::{JobId, TaskId},
    worker::{WorkerRequest, WorkerResult},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{File, Metadata, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    sync::{Arc, Mutex},
};

const MAX_BYTES: u64 = 64 * 1024;
const EXHAUSTED: &str = "worker-call budget exhausted";

type Publisher = fn(&Path, &[u8]) -> Result<()>;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reservation {
    job_id: JobId,
    task_id: TaskId,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    schema_version: u32,
    fingerprint: String,
    limits: FinalCorrectionLimits,
    worker_calls: Vec<Reservation>,
}

/// Last acknowledged reservations. Poison means disk effects may be uncertain;
/// these counts MUST NOT be used to authorize further execution in that case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetStatus {
    pub worker_calls: usize,
    pub remaining_worker_calls: usize,
    pub poisoned: bool,
}

pub struct Ledger {
    path: PathBuf,
    snapshot: Snapshot,
    expected_bytes: Vec<u8>,
    poisoned: bool,
    publish: Publisher,
}

impl Ledger {
    /// Exclusively initializes a ledger in an existing controlled directory.
    /// Existing files are never replaced, even when foreign or malformed.
    /// A failed initialization leaves any partially written owned file as evidence.
    pub fn create_new(
        path: &Path,
        fingerprint: &str,
        limits: FinalCorrectionLimits,
    ) -> Result<Self> {
        validate_binding(fingerprint, &limits)?;
        let path = checked_absolute(path)?;
        check_paths(&path, true)?;
        let snapshot = Snapshot {
            schema_version: 1,
            fingerprint: fingerprint.into(),
            limits,
            worker_calls: Vec::new(),
        };
        let expected_bytes = serde_json::to_vec(&snapshot)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(&expected_bytes)?;
        file.sync_all()?;
        if let Some(parent) = path.parent().and_then(|p| File::open(p).ok()) {
            let _ = parent.sync_all();
        }
        Ok(Self {
            path,
            snapshot,
            expected_bytes,
            poisoned: false,
            publish: journal::atomic_write,
        })
    }

    /// Never creates or repairs a missing/corrupt ledger. Journal lifecycle
    /// authority must be checked independently, including before any resumed work.
    pub fn open_existing(
        path: &Path,
        fingerprint: &str,
        limits: FinalCorrectionLimits,
    ) -> Result<Self> {
        validate_binding(fingerprint, &limits)?;
        let path = checked_absolute(path)?;
        let (snapshot, expected_bytes) = read_validated(&path, fingerprint, &limits)?;
        Ok(Self {
            path,
            snapshot,
            expected_bytes,
            poisoned: false,
            publish: journal::atomic_write,
        })
    }

    /// Trusted persistence injection for fault tests. The publisher MUST durably
    /// publish the exact bytes before returning Ok. Normal consumers use open_existing.
    /// Any Err (including after publication) irreversibly poisons this object.
    pub fn open_existing_with_publisher(
        path: &Path,
        fingerprint: &str,
        limits: FinalCorrectionLimits,
        publisher: fn(&Path, &[u8]) -> Result<()>,
    ) -> Result<Self> {
        let mut ledger = Self::open_existing(path, fingerprint, limits)?;
        ledger.publish = publisher;
        Ok(ledger)
    }

    pub fn status(&self) -> BudgetStatus {
        BudgetStatus {
            worker_calls: self.snapshot.worker_calls.len(),
            remaining_worker_calls: self.snapshot.limits.max_worker_calls as usize
                - self.snapshot.worker_calls.len(),
            poisoned: self.poisoned,
        }
    }

    /// Reserves the actual request identity before dispatch. No refund exists,
    /// including when the worker errors, panics or the awaiting future is dropped.
    pub fn reserve(&mut self, job: JobId, task: TaskId) -> Result<()> {
        if self.poisoned {
            return Err(configuration("worker-call ledger is poisoned"));
        }
        let disk = read_validated(
            &self.path,
            &self.snapshot.fingerprint,
            &self.snapshot.limits,
        );
        let (_, bytes) = match disk {
            Ok(value) => value,
            Err(error) => {
                self.poisoned = true;
                return Err(error);
            }
        };
        if bytes != self.expected_bytes {
            self.poisoned = true;
            return Err(configuration("worker-call ledger snapshot drift"));
        }
        if self
            .snapshot
            .worker_calls
            .iter()
            .any(|r| r.job_id == job && r.task_id == task)
        {
            return Err(configuration("duplicate worker-call reservation"));
        }
        if self.snapshot.worker_calls.len() >= self.snapshot.limits.max_worker_calls as usize {
            return Err(configuration(EXHAUSTED));
        }
        let mut next = self.snapshot.clone();
        next.worker_calls.push(Reservation {
            job_id: job,
            task_id: task,
        });
        let bytes = serde_json::to_vec(&next)?;
        self.poisoned = true;
        (self.publish)(&self.path, &bytes)?;
        self.snapshot = next;
        self.expected_bytes = bytes;
        self.poisoned = false;
        Ok(())
    }
}

fn configuration(message: &str) -> Error {
    Error::Configuration(message.into())
}

fn validate_binding(fingerprint: &str, limits: &FinalCorrectionLimits) -> Result<()> {
    limits.validate()?;
    if fingerprint.len() != 64
        || !fingerprint
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(configuration(
            "expected a 64-character lowercase hex frozen-contract fingerprint",
        ));
    }
    Ok(())
}

fn read_validated(
    path: &Path,
    fingerprint: &str,
    limits: &FinalCorrectionLimits,
) -> Result<(Snapshot, Vec<u8>)> {
    check_paths(path, false)?;
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(configuration("worker-call ledger exceeds 64 KiB"));
    }
    let snapshot: Snapshot = serde_json::from_slice(&bytes)?;
    validate_binding(&snapshot.fingerprint, &snapshot.limits)?;
    if snapshot.schema_version != 1
        || snapshot.fingerprint != fingerprint
        || snapshot.limits != *limits
    {
        return Err(configuration(
            "worker-call ledger schema or frozen binding mismatch",
        ));
    }
    if snapshot.worker_calls.len() > 64
        || snapshot.worker_calls.len() > limits.max_worker_calls as usize
    {
        return Err(configuration("worker-call ledger exceeds reservation cap"));
    }
    let mut seen = HashSet::new();
    for entry in &snapshot.worker_calls {
        if !seen.insert((entry.job_id, entry.task_id)) {
            return Err(configuration("duplicate persisted worker-call reservation"));
        }
    }
    Ok((snapshot, bytes))
}

fn checked_absolute(path: &Path) -> Result<PathBuf> {
    if path
        .components()
        .any(|part| matches!(part, Component::ParentDir))
        || path.file_name().is_none()
    {
        return Err(configuration(
            "ledger path must name a file without parent traversal",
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
        } // FILE_ATTRIBUTE_REPARSE_POINT
    }
    metadata.file_type().is_symlink()
}

fn check_paths(path: &Path, allow_missing_leaf: bool) -> Result<()> {
    for parent in path.ancestors().skip(1) {
        let metadata = std::fs::symlink_metadata(parent)?;
        if redirected(&metadata) || !metadata.is_dir() {
            return Err(configuration(
                "ledger parent must be a non-redirected directory",
            ));
        }
    }
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if redirected(&metadata) || !metadata.is_file() => Err(configuration(
            "ledger must be a non-redirected regular file",
        )),
        Ok(_) => Ok(()),
        Err(error) if allow_missing_leaf && error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Composes with the real worker without changing its request, result or error.
/// Exhaustion is Configuration; lifecycle Failed/Unknown remains the controller's
/// decision. The std mutex serializes only reservation IO, never inner execution.
pub struct BudgetedWorker {
    inner: Arc<dyn SliceWorker>,
    ledger: Arc<Mutex<Ledger>>,
}

impl BudgetedWorker {
    pub fn new(inner: Arc<dyn SliceWorker>, ledger: Arc<Mutex<Ledger>>) -> Self {
        Self { inner, ledger }
    }
}

#[async_trait]
impl SliceWorker for BudgetedWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        {
            let mut ledger = self
                .ledger
                .lock()
                .map_err(|_| configuration("worker-call ledger mutex is poisoned"))?;
            ledger.reserve(req.job_id, req.task_id)?;
        }
        self.inner.execute(req).await
    }
}
