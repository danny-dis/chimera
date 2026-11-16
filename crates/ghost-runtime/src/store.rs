// store.rs - Durable file-backed job store
//
// Factory truth survives process restarts (DECISIONS.md: durable lineage).
// One JSON file per job under <root>/<job-id>.json.
//
// Concurrency model (all with std + existing dependencies only):
// - Every mutating operation (including delete) holds a per-record kernel
//   lock on a stable .<job-id>.lock file. OS handle ownership, not file age,
//   decides when the lock is free. Crash/exit releases it automatically.
//   Coordination files intentionally remain: unlinking them would allow
//   simultaneous writers to lock different inodes for the same job.
// - Every commit is staged through a temp file whose name is unique per call
//   (`<root>/.<job-id>.<pid>.<counter>.<nanos>.tmp`), fsynced, then atomically
//   renamed over the record. Same-directory rename is atomic on Unix and
//   Windows (Rust's `rename` replaces the destination on both), so readers
//   only ever see a whole old record or a whole new one, and concurrent
//   writers can never steal or delete each other's temp file: each operation
//   removes only the temp it created. Crash temps are inert dotfiles skipped
//   by `list` and reaped only for the locked record after `TEMP_STALE_AFTER`.
// - Reads validate identity: a record whose embedded `job.id` disagrees with
//   its filename is reported as corrupt, never served as the wrong job.
// - `update` refuses to regress a terminal record (succeeded/failed/cancelled)
//   back to a non-terminal status, or to a different terminal status, so a
//   stale worker snapshot cannot overwrite an acknowledged cancellation. It
//   also refuses to overwrite a corrupt record: repair must be explicit, and
//   the corrupt bytes are preserved for diagnosis.
//
// Durability honesty: each commit fsyncs the staged temp file before the
// rename and attempts a best-effort directory fsync after it (silently skipped
// where the OS disallows opening directories, e.g. Windows). This narrows
// crash windows but is NOT a power-loss guarantee: no fsync discipline here
// can promise survival of OS/machine power loss, and none is claimed.

use ghost_core::error::{Error, Result};
use ghost_core::ids::JobId;
use ghost_core::job::Job;
use ghost_core::ports::JobStore;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tracing::{debug, info};

/// Async backoff for a held OS lock; acquisition has a wall-clock deadline.
const LOCK_RETRY_DELAY: Duration = Duration::from_millis(10);
/// How old a leftover temp file must be before it is opportunistically reaped.
/// Age-gated so a live commit staged by another thread/process is never
/// touched; only crash debris qualifies.
const TEMP_STALE_AFTER: Duration = Duration::from_secs(60 * 60);

/// Process-wide counter that makes every staged temp/lock marker unique, even
/// for back-to-back commits from the same thread.
static COMMIT_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Job store backed by a directory of JSON records.
#[derive(Debug, Clone)]
pub struct FileJobStore {
    root: PathBuf,
}

impl FileJobStore {
    /// Create a store rooted at `root`. The directory is created on demand.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Root directory of the store.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn record_path(&self, id: JobId) -> PathBuf {
        self.root.join(format!("{}.json", id))
    }

    fn lock_path(&self, id: JobId) -> PathBuf {
        self.root.join(format!(".{}.lock", id))
    }

    fn ensure_root(&self) -> Result<()> {
        std::fs::create_dir_all(&self.root).map_err(|e| {
            Error::Execution(format!(
                "Failed to create job store root {}: {}",
                self.root.display(),
                e
            ))
        })
    }

    /// Best-effort reaping of crash-debris temp files. Never fails the
    /// surrounding operation; never touches fresh (possibly live) temps.
    fn cleanup_stale_temps(&self, id: JobId) {
        let entries = match std::fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(_) => return,
        };
        let now = SystemTime::now();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with(&format!(".{id}.")) || !name.ends_with(".tmp") {
                continue;
            }
            let is_stale = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|mtime| now.duration_since(mtime).ok())
                .map(|age| age > TEMP_STALE_AFTER)
                .unwrap_or(false);
            if is_stale {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    /// Hold a stable OS lock. A live holder is NEVER evicted by file age.
    /// The kernel releases the lock on handle close, panic, or process exit.
    /// Wait asynchronously so contention cannot block the Tokio executor.
    async fn acquire_lock(&self, id: JobId) -> Result<JobLock> {
        self.ensure_root()?;
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.lock_path(id))
            .map_err(|e| Error::Execution(format!("Failed to open job lock for {id}: {e}")))?;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(JobLock { _file: file }),
                Err(std::fs::TryLockError::WouldBlock) => {
                    if tokio::time::Instant::now() >= deadline {
                        return Err(Error::Execution(format!(
                            "Timed out acquiring job lock for {id} under contention"
                        )));
                    }
                    tokio::time::sleep(LOCK_RETRY_DELAY).await;
                }
                Err(std::fs::TryLockError::Error(e)) => {
                    return Err(Error::Execution(format!(
                        "Failed to acquire job lock for {id}: {e}"
                    )));
                }
            }
        }
    }

    /// Stage `job` in a temp file unique to this call and fsync it.
    /// Returns the temp path; the caller commits it with an atomic rename.
    fn stage_temp(&self, id: JobId, job: &Job) -> Result<PathBuf> {
        let tmp_path = self.root.join(format!(
            ".{}.{}.{}.{}.tmp",
            id,
            std::process::id(),
            COMMIT_COUNTER.fetch_add(1, Ordering::Relaxed),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
        ));
        let json = serde_json::to_string_pretty(job)?;
        let write_result = (|| -> std::io::Result<()> {
            use std::io::Write as _;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp_path)?;
            file.write_all(json.as_bytes())?;
            file.flush()?;
            // Fsync the staged content before the atomic rename so the commit
            // does not point at unwritten data. Crash-consistency hardening,
            // not a power-loss guarantee (see module docs).
            file.sync_all()?;
            Ok(())
        })();
        if let Err(e) = write_result {
            // Remove only the temp this call created; other writers' temps
            // have distinct names and are never touched here.
            let _ = std::fs::remove_file(&tmp_path);
            return Err(Error::Execution(format!(
                "Failed to stage job record {}: {}",
                id, e
            )));
        }
        Ok(tmp_path)
    }

    /// Atomically publish a staged temp over the record path, then best-effort
    /// fsync the directory entry. Same-directory rename is atomic on Unix and
    /// Windows. The directory fsync is attempted where the OS allows opening
    /// directories and silently skipped elsewhere (e.g. Windows); failures
    /// never fail the commit.
    fn commit_staged(&self, tmp_path: &Path, final_path: &Path, id: JobId) -> Result<()> {
        if let Err(e) = std::fs::rename(tmp_path, final_path) {
            let _ = std::fs::remove_file(tmp_path);
            return Err(Error::Execution(format!(
                "Failed to commit job record {}: {}",
                id, e
            )));
        }
        if let Ok(dir) = std::fs::File::open(&self.root) {
            let _ = dir.sync_all();
        }
        Ok(())
    }

    /// Read and validate the record at `path`: malformed JSON and embedded-id
    /// mismatches are both reported as corruption, never served silently.
    fn read_validated(&self, id: JobId) -> Result<Job> {
        let path = self.record_path(id);
        let content = std::fs::read_to_string(&path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Error::NotFound(format!("Job {} not found", id)),
            _ => Error::Execution(format!("Failed to read job {}: {}", id, e)),
        })?;
        let job: Job = serde_json::from_str(&content)
            .map_err(|e| Error::Execution(format!("Job record {} is corrupt: {}", id, e)))?;
        if job.id != id {
            return Err(Error::Execution(format!(
                "Job record {} is corrupt: identity mismatch (embedded job id {} disagrees with filename)",
                id, job.id
            )));
        }
        Ok(job)
    }

    /// Guard against terminal regression: once a record is terminal
    /// (succeeded/failed/cancelled), it must never move back to a
    /// non-terminal status nor to a different terminal status. This is what
    /// stops a stale running snapshot from overwriting an acknowledged
    /// cancellation.
    fn check_no_terminal_regression(current: &Job, replacement: &Job) -> Result<()> {
        if current.status.is_terminal() && current.status != replacement.status {
            return Err(Error::Validation(format!(
                "Job {} is terminal ({}): refusing transition to {}",
                current.id, current.status, replacement.status
            )));
        }
        Ok(())
    }
}

/// The stable lock file must not be unlinked: doing so splits coordination
/// between old and newly opened handles. File close releases the kernel lock.
struct JobLock {
    _file: std::fs::File,
}

impl JobLock {
    fn release(self) {
        drop(self);
    }
}

#[async_trait::async_trait]
impl JobStore for FileJobStore {
    async fn create(&self, job: &Job) -> Result<()> {
        // Serialized under the per-record lock: the exists-check and the
        // commit are one critical section, so exactly one concurrent creator
        // wins and every loser sees the committed record and reports a
        // duplicate (Validation), never a commit failure.
        let lock = self.acquire_lock(job.id).await?;
        self.cleanup_stale_temps(job.id);
        if self.record_path(job.id).exists() {
            lock.release();
            return Err(Error::Validation(format!("Job {} already exists", job.id)));
        }
        let tmp = match self.stage_temp(job.id, job) {
            Ok(tmp) => tmp,
            Err(e) => {
                lock.release();
                return Err(e);
            }
        };
        let final_path = self.record_path(job.id);
        let result = self.commit_staged(&tmp, &final_path, job.id);
        lock.release();
        result?;
        debug!(job_id = %job.id, "Created job record");
        Ok(())
    }

    async fn get(&self, id: JobId) -> Result<Job> {
        self.read_validated(id)
    }

    async fn update(&self, job: &Job) -> Result<()> {
        let lock = self.acquire_lock(job.id).await?;
        self.cleanup_stale_temps(job.id);
        // Read the committed truth first: a missing record stays NotFound, a
        // corrupt record is reported and its bytes are preserved (repair must
        // be explicit, never a blind overwrite), and a terminal record
        // refuses regression.
        let current = match self.read_validated(job.id) {
            Ok(current) => current,
            Err(e) => {
                lock.release();
                return Err(e);
            }
        };
        if let Err(e) = Self::check_no_terminal_regression(&current, job) {
            lock.release();
            return Err(e);
        }
        let tmp = match self.stage_temp(job.id, job) {
            Ok(tmp) => tmp,
            Err(e) => {
                lock.release();
                return Err(e);
            }
        };
        let final_path = self.record_path(job.id);
        let result = self.commit_staged(&tmp, &final_path, job.id);
        lock.release();
        result?;
        debug!(job_id = %job.id, status = %job.status, "Updated job record");
        Ok(())
    }

    async fn compare_and_set(&self, expected: &Job, replacement: &Job) -> Result<bool> {
        if expected.id != replacement.id {
            return Err(Error::Validation(format!(
                "compare_and_set record mismatch: expected {} but replacement {}",
                expected.id, replacement.id
            )));
        }
        let id = replacement.id;
        let lock = self.acquire_lock(id).await?;
        self.cleanup_stale_temps(id);
        let current = match self.read_validated(id) {
            Ok(current) => current,
            Err(Error::NotFound(_)) => {
                // No stored state: `expected` cannot match; nothing written.
                lock.release();
                return Ok(false);
            }
            Err(e) => {
                // Corrupt record: report it and preserve the bytes, as in
                // `update`. Repair must be explicit.
                lock.release();
                return Err(e);
            }
        };
        // Exact expected serialized state: field-for-field JSON value equality
        // over the canonical serialization (Job carries no revision field, so
        // the whole snapshot is the comparison basis, timestamps included).
        // A stale snapshot returns Ok(false) WITHOUT writing, so a stale
        // running completion can never overwrite an acknowledged
        // cancellation; only the holder of the current state commits.
        let matches = serde_json::to_value(&current).map_err(Error::from)?
            == serde_json::to_value(expected).map_err(Error::from)?;
        if !matches {
            lock.release();
            return Ok(false);
        }
        if let Err(e) = Self::check_no_terminal_regression(&current, replacement) {
            lock.release();
            return Err(e);
        }
        let tmp = match self.stage_temp(id, replacement) {
            Ok(tmp) => tmp,
            Err(e) => {
                lock.release();
                return Err(e);
            }
        };
        let final_path = self.record_path(id);
        let result = self.commit_staged(&tmp, &final_path, id);
        lock.release();
        result?;
        debug!(job_id = %id, "compare_and_set committed");
        Ok(true)
    }

    async fn list_bounded(&self, max_records: usize, max_bytes: usize) -> Result<Vec<Job>> {
        let root = self.root.clone();
        crate::bounded_store::run(move || crate::bounded_store::list(&root, max_records, max_bytes))
            .await
    }

    async fn get_bounded(&self, id: JobId, max_bytes: usize) -> Result<Job> {
        let root = self.root.clone();
        crate::bounded_store::run(move || crate::bounded_store::get(&root, id, max_bytes)).await
    }

    async fn list(&self) -> Result<Vec<Job>> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }
        let entries = std::fs::read_dir(&self.root).map_err(|e| {
            Error::Execution(format!(
                "Failed to list job store {}: {}",
                self.root.display(),
                e
            ))
        })?;

        let mut jobs = Vec::new();
        for entry in entries {
            let entry = entry
                .map_err(|e| Error::Execution(format!("Failed to read job store entry: {}", e)))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            // Skip temp/lock files and anything that is not <uuid>.json
            if !name.ends_with(".json") || name.starts_with('.') {
                continue;
            }
            let stem = name.trim_end_matches(".json");
            let Ok(id) = stem.parse::<JobId>() else {
                continue;
            };
            // A corrupt record must not silently vanish from the listing;
            // surface it so the operator can see the store is damaged.
            // Identity mismatches surface here too via read_validated.
            jobs.push(self.get(id).await?);
        }

        // Newest first.
        jobs.sort_by_key(|job| std::cmp::Reverse(job.created_at));
        Ok(jobs)
    }

    async fn delete(&self, id: JobId) -> Result<()> {
        let _lock = self.acquire_lock(id).await?;
        let path = self.record_path(id);
        match std::fs::remove_file(&path) {
            Ok(()) => {
                info!(job_id = %id, "Deleted job record");
                Ok(())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Error::Execution(format!(
                "Failed to delete job {}: {}",
                id, e
            ))),
        }
    }

    async fn exists(&self, id: JobId) -> bool {
        self.record_path(id).exists()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::job::JobType;

    fn store() -> (tempfile::TempDir, FileJobStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = FileJobStore::new(dir.path());
        (dir, store)
    }

    #[tokio::test]
    async fn create_then_get_roundtrips() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({"repo": "x"}))
            .with_description("roundtrip");
        store.create(&job).await.unwrap();

        let fetched = store.get(job.id).await.unwrap();
        assert_eq!(fetched.id, job.id);
        assert_eq!(fetched.job_type, JobType::Analyze);
        assert_eq!(fetched.description.as_deref(), Some("roundtrip"));
        assert_eq!(fetched.input, serde_json::json!({"repo": "x"}));
    }

    #[tokio::test]
    async fn create_rejects_duplicate_id() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Verify, serde_json::json!({}));
        store.create(&job).await.unwrap();
        let err = store.create(&job).await.unwrap_err();
        assert!(err.is_validation());
    }

    #[tokio::test]
    async fn get_missing_job_is_not_found() {
        let (_dir, store) = store();
        let err = store.get(JobId::new()).await.unwrap_err();
        assert!(err.is_not_found());
    }

    #[tokio::test]
    async fn update_persists_status_change() {
        let (_dir, store) = store();
        let mut job = Job::new(JobType::Generate, serde_json::json!({}));
        store.create(&job).await.unwrap();

        job.mark_running();
        job.mark_succeeded(serde_json::json!({"ok": true}));
        store.update(&job).await.unwrap();

        let fetched = store.get(job.id).await.unwrap();
        assert_eq!(fetched.status, ghost_core::job::JobStatus::Succeeded);
        assert_eq!(fetched.result, Some(serde_json::json!({"ok": true})));
    }

    #[tokio::test]
    async fn update_missing_job_is_not_found() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Repair, serde_json::json!({}));
        let err = store.update(&job).await.unwrap_err();
        assert!(err.is_not_found());
    }

    #[tokio::test]
    async fn exists_reflects_store_state() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Maintain, serde_json::json!({}));
        assert!(!store.exists(job.id).await);
        store.create(&job).await.unwrap();
        assert!(store.exists(job.id).await);
        store.delete(job.id).await.unwrap();
        assert!(!store.exists(job.id).await);
    }

    #[tokio::test]
    async fn list_is_newest_first_and_skips_temp_files() {
        let (_dir, store) = store();
        let mut first = Job::new(JobType::Analyze, serde_json::json!({}));
        first.created_at = chrono::Utc::now() - chrono::Duration::seconds(60);
        let second = Job::new(JobType::Analyze, serde_json::json!({}));

        store.create(&first).await.unwrap();
        store.create(&second).await.unwrap();
        // A stray temp file must not be parsed as a job.
        std::fs::write(dir_file(&store, ".leftover.json.tmp"), b"{}").unwrap();

        let jobs = store.list().await.unwrap();
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].id, second.id, "newest first");
        assert_eq!(jobs[1].id, first.id);
    }

    #[tokio::test]
    async fn list_on_empty_store_is_empty() {
        let (_dir, store) = store();
        assert!(store.list().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn delete_is_idempotent() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        store.create(&job).await.unwrap();
        store.delete(job.id).await.unwrap();
        // Second delete must not error.
        store.delete(job.id).await.unwrap();
    }

    #[tokio::test]
    async fn survives_a_fresh_store_instance() {
        // The point of the durable store: a new process sees the same truth.
        let dir = tempfile::tempdir().unwrap();
        let job = Job::new(JobType::Transform, serde_json::json!({"n": 1}));
        {
            let store = FileJobStore::new(dir.path());
            store.create(&job).await.unwrap();
        }
        let reopened = FileJobStore::new(dir.path());
        let fetched = reopened.get(job.id).await.unwrap();
        assert_eq!(fetched.id, job.id);
    }

    #[tokio::test]
    async fn corrupt_record_is_reported_not_ignored() {
        let (_dir, store) = store();
        let id = JobId::new();
        std::fs::write(dir_file(&store, &format!("{}.json", id)), b"{not json").unwrap();
        let err = store.get(id).await.unwrap_err();
        assert!(err.to_string().contains("corrupt"));
    }

    #[tokio::test]
    async fn get_rejects_identity_mismatch() {
        let (_dir, store) = store();
        let expected = Job::new(JobType::Analyze, serde_json::json!({}));
        let foreign = Job::new(JobType::Verify, serde_json::json!({"foreign": true}));
        std::fs::write(
            dir_file(&store, &format!("{}.json", expected.id)),
            serde_json::to_vec(&foreign).unwrap(),
        )
        .unwrap();
        let err = store.get(expected.id).await.unwrap_err();
        assert!(err.to_string().contains("corrupt"), "unexpected: {err}");
    }

    #[tokio::test]
    async fn update_refuses_terminal_regression() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        store.create(&job).await.unwrap();
        let mut cancelled = store.get(job.id).await.unwrap();
        cancelled.mark_cancelled();
        store.update(&cancelled).await.unwrap();

        // Stale snapshot still at Pending, now marked running: must be refused.
        let mut stale = store.get(job.id).await.unwrap();
        assert_eq!(stale.status, ghost_core::job::JobStatus::Cancelled);
        stale.status = ghost_core::job::JobStatus::Running;
        let err = store.update(&stale).await.unwrap_err();
        assert!(err.is_validation(), "unexpected: {err}");

        let persisted = store.get(job.id).await.unwrap();
        assert_eq!(persisted.status, ghost_core::job::JobStatus::Cancelled);
    }

    #[tokio::test]
    async fn update_preserves_corrupt_bytes() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        let path = dir_file(&store, &format!("{}.json", job.id));
        let corrupt = b"{truncated durable record".to_vec();
        std::fs::write(&path, &corrupt).unwrap();
        let err = store.update(&job).await.unwrap_err();
        assert!(err.to_string().contains("corrupt"), "unexpected: {err}");
        assert_eq!(std::fs::read(&path).unwrap(), corrupt);
    }

    #[tokio::test]
    async fn cas_commits_when_expected_matches() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        store.create(&job).await.unwrap();
        let current = store.get(job.id).await.unwrap();

        let mut replacement = current.clone();
        replacement.mark_running();
        assert!(store.compare_and_set(&current, &replacement).await.unwrap());

        let persisted = store.get(job.id).await.unwrap();
        assert_eq!(persisted.status, ghost_core::job::JobStatus::Running);
    }

    #[tokio::test]
    async fn cas_returns_false_for_stale_expected_and_writes_nothing() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        store.create(&job).await.unwrap();

        // A concurrent commit moves the record forward...
        let current = store.get(job.id).await.unwrap();
        let mut next = current.clone();
        next.description = Some("winner".to_string());
        assert!(store.compare_and_set(&current, &next).await.unwrap());

        // ...so the stale pre-commit snapshot no longer matches: false, no write.
        let mut stale_replacement = current.clone();
        stale_replacement.description = Some("stale".to_string());
        assert!(!store
            .compare_and_set(&current, &stale_replacement)
            .await
            .unwrap());

        let persisted = store.get(job.id).await.unwrap();
        assert_eq!(persisted.description.as_deref(), Some("winner"));
    }

    #[tokio::test]
    async fn cas_stale_running_cannot_overwrite_cancellation() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        store.create(&job).await.unwrap();
        let snapshot = store.get(job.id).await.unwrap();

        let mut cancelled = snapshot.clone();
        cancelled.mark_cancelled();
        assert!(store.compare_and_set(&snapshot, &cancelled).await.unwrap());

        let mut stale_running = snapshot.clone();
        stale_running.mark_running();
        assert!(!store
            .compare_and_set(&snapshot, &stale_running)
            .await
            .unwrap());

        let persisted = store.get(job.id).await.unwrap();
        assert_eq!(persisted.status, ghost_core::job::JobStatus::Cancelled);
    }

    #[tokio::test]
    async fn cas_missing_record_returns_false_without_creating() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        let mut replacement = job.clone();
        replacement.mark_running();
        assert!(!store.compare_and_set(&job, &replacement).await.unwrap());
        assert!(!store.exists(job.id).await);
    }

    #[tokio::test]
    async fn cas_rejects_mismatched_ids() {
        let (_dir, store) = store();
        let a = Job::new(JobType::Analyze, serde_json::json!({}));
        let b = Job::new(JobType::Verify, serde_json::json!({}));
        let err = store.compare_and_set(&a, &b).await.unwrap_err();
        assert!(err.is_validation(), "unexpected: {err}");
    }

    #[tokio::test]
    async fn staged_temps_are_distinct_per_call() {
        let (_dir, store) = store();
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        let first = store.stage_temp(job.id, &job).unwrap();
        let second = store.stage_temp(job.id, &job).unwrap();
        assert_ne!(first, second);
        std::fs::remove_file(&first).unwrap();
        std::fs::remove_file(&second).unwrap();
    }

    fn dir_file(store: &FileJobStore, name: &str) -> PathBuf {
        store.root().join(name)
    }
}
