// store.rs - Durable file-backed job store
//
// Factory truth survives process restarts (DECISIONS.md: durable lineage).
// One JSON file per job under <root>/<job-id>.json, written atomically
// (temp file + rename) so a crash mid-write cannot corrupt a record.

use ghost_core::error::{Error, Result};
use ghost_core::ids::JobId;
use ghost_core::job::Job;
use ghost_core::ports::JobStore;
use std::path::{Path, PathBuf};
use tracing::{debug, info};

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

    fn ensure_root(&self) -> Result<()> {
        std::fs::create_dir_all(&self.root).map_err(|e| {
            Error::Execution(format!(
                "Failed to create job store root {}: {}",
                self.root.display(),
                e
            ))
        })
    }

    /// Write the record atomically: write to a sibling temp file, then rename.
    /// Rename is atomic on the same filesystem, so readers never see a
    /// half-written record.
    fn write_atomic(&self, id: JobId, job: &Job) -> Result<()> {
        self.ensure_root()?;
        let final_path = self.record_path(id);
        let tmp_path = self.root.join(format!(".{}.json.tmp", id));

        let json = serde_json::to_string_pretty(job)?;
        std::fs::write(&tmp_path, json.as_bytes()).map_err(|e| {
            Error::Execution(format!("Failed to write job record {}: {}", id, e))
        })?;
        std::fs::rename(&tmp_path, &final_path).map_err(|e| {
            // Best-effort cleanup of the temp file on failure.
            let _ = std::fs::remove_file(&tmp_path);
            Error::Execution(format!("Failed to commit job record {}: {}", id, e))
        })?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl JobStore for FileJobStore {
    async fn create(&self, job: &Job) -> Result<()> {
        if self.record_path(job.id).exists() {
            return Err(Error::Validation(format!(
                "Job {} already exists",
                job.id
            )));
        }
        self.write_atomic(job.id, job)?;
        debug!(job_id = %job.id, "Created job record");
        Ok(())
    }

    async fn get(&self, id: JobId) -> Result<Job> {
        let path = self.record_path(id);
        let content = std::fs::read_to_string(&path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Error::NotFound(format!("Job {} not found", id)),
            _ => Error::Execution(format!("Failed to read job {}: {}", id, e)),
        })?;
        serde_json::from_str(&content).map_err(|e| {
            Error::Execution(format!("Job record {} is corrupt: {}", id, e))
        })
    }

    async fn update(&self, job: &Job) -> Result<()> {
        if !self.record_path(job.id).exists() {
            return Err(Error::NotFound(format!("Job {} not found", job.id)));
        }
        self.write_atomic(job.id, job)?;
        debug!(job_id = %job.id, status = %job.status, "Updated job record");
        Ok(())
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
            let entry = entry.map_err(|e| {
                Error::Execution(format!("Failed to read job store entry: {}", e))
            })?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            // Skip temp files and anything that is not <uuid>.json
            if !name.ends_with(".json") || name.starts_with('.') {
                continue;
            }
            let stem = name.trim_end_matches(".json");
            let Ok(id) = stem.parse::<JobId>() else {
                continue;
            };
            // A corrupt record must not silently vanish from the listing;
            // surface it so the operator can see the store is damaged.
            jobs.push(self.get(id).await?);
        }

        // Newest first.
        jobs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(jobs)
    }

    async fn delete(&self, id: JobId) -> Result<()> {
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
    use tempfile::tempdir;

    fn store() -> (tempfile::TempDir, FileJobStore) {
        let dir = tempdir().unwrap();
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
        let dir = tempdir().unwrap();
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

    fn dir_file(store: &FileJobStore, name: &str) -> PathBuf {
        store.root().join(name)
    }
}
