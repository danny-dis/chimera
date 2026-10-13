// cas.rs — Delegate job transitions to the store's canonical atomic CAS.

use async_trait::async_trait;
use ghost_core::error::{Error, Result};
use ghost_core::job::Job;
use ghost_core::ports::JobStore;
use std::sync::Arc;

/// Canonical compare-and-set over any `JobStore`.
///
/// - `expected` and `replacement` MUST share the same job id; a mismatch is a
///   validation error (fails closed, no write).
/// - Returns `Ok(true)` if the replacement was durably written, `Ok(false)`
///   if the current record differs from `expected` (concurrent mutation wins,
///   caller must re-read and decide; NEVER retry blindly into a terminal
///   state).
pub async fn compare_and_set(
    store: &Arc<dyn JobStore + Send + Sync>,
    expected: &Job,
    replacement: &Job,
) -> Result<bool> {
    store.compare_and_set(expected, replacement).await
}

/// Legacy public compatibility contract. The default fails closed: stores that do not support
/// atomic CAS must return a Configuration error, never `Ok(true)` and never
/// a blind overwrite.
#[async_trait]
pub trait JobStoreCas: Send + Sync {
    async fn compare_and_set(&self, expected: &Job, replacement: &Job) -> Result<bool> {
        let _ = (expected, replacement);
        Err(Error::Configuration(
            "compare_and_set not supported by this store; refusing to overwrite (fails closed)"
                .into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::ids::JobId;
    use ghost_core::job::{JobStatus, JobType};
    use ghost_runtime::FileJobStore;

    fn test_store(dir: &std::path::Path) -> Arc<dyn JobStore + Send + Sync> {
        Arc::new(FileJobStore::new(dir.join("jobs")))
    }

    #[tokio::test]
    async fn cas_writes_when_expected_matches() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path());
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        store.create(&job).await.unwrap();
        let mut next = job.clone();
        next.mark_running();
        assert!(compare_and_set(&store, &job, &next).await.unwrap());
        assert_eq!(store.get(job.id).await.unwrap().status, JobStatus::Running);
    }

    #[tokio::test]
    async fn cas_refuses_stale_expected_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path());
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        store.create(&job).await.unwrap();
        // Concurrent cancellation lands first.
        let mut cancelled = store.get(job.id).await.unwrap();
        cancelled.mark_cancelled();
        store.update(&cancelled).await.unwrap();
        // Stale claim (Pending -> Running) must fail and must NOT overwrite.
        let mut stale_claim = job.clone();
        stale_claim.mark_running();
        assert!(!compare_and_set(&store, &job, &stale_claim).await.unwrap());
        assert_eq!(
            store.get(job.id).await.unwrap().status,
            JobStatus::Cancelled
        );
    }

    #[tokio::test]
    async fn cas_rejects_id_mismatch_closed() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path());
        let a = Job::new(JobType::Analyze, serde_json::json!({}));
        let b = Job::new(JobType::Verify, serde_json::json!({}));
        let err = compare_and_set(&store, &a, &b).await.unwrap_err();
        assert!(err.is_validation());
    }

    struct UnsupportedStore(FileJobStore);

    #[async_trait]
    impl JobStore for UnsupportedStore {
        async fn create(&self, job: &Job) -> Result<()> {
            self.0.create(job).await
        }
        async fn get(&self, id: JobId) -> Result<Job> {
            self.0.get(id).await
        }
        async fn update(&self, job: &Job) -> Result<()> {
            self.0.update(job).await
        }
        async fn list(&self) -> Result<Vec<Job>> {
            self.0.list().await
        }
        async fn delete(&self, id: JobId) -> Result<()> {
            self.0.delete(id).await
        }
        async fn exists(&self, id: JobId) -> bool {
            self.0.exists(id).await
        }
    }

    #[tokio::test]
    async fn adapter_must_use_canonical_store_cas() {
        let dir = tempfile::tempdir().unwrap();
        let store: Arc<dyn JobStore + Send + Sync> =
            Arc::new(UnsupportedStore(FileJobStore::new(dir.path())));
        let job = Job::new(JobType::Analyze, serde_json::json!({}));
        store.create(&job).await.unwrap();
        let mut replacement = job.clone();
        replacement.mark_running();
        let err = compare_and_set(&store, &job, &replacement)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("not supported"));
        assert_eq!(store.get(job.id).await.unwrap().status, JobStatus::Pending);
    }

    #[tokio::test]
    async fn default_trait_fails_closed() {
        struct NoCas;
        #[async_trait]
        impl JobStoreCas for NoCas {}
        let a = Job::new(JobType::Analyze, serde_json::json!({}));
        let b = a.clone();
        let err = NoCas.compare_and_set(&a, &b).await.unwrap_err();
        assert!(err.to_string().contains("fails closed"));
    }
}
