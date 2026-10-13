// workspace.rs - Workspace management

use ghost_core::error::{Error, Result};
use ghost_core::ids::JobId;
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::info;

/// A workspace for a job
#[derive(Debug, Clone)]
pub struct Workspace {
    pub job_id: JobId,
    pub path: PathBuf,
}

/// Local filesystem workspace manager
#[derive(Debug, Clone)]
pub struct LocalWorkspaceManager {
    root: PathBuf,
}

impl LocalWorkspaceManager {
    /// Create a new workspace manager with the given root directory
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Get the root directory
    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[async_trait::async_trait]
impl ghost_core::ports::WorkspaceManager for LocalWorkspaceManager {
    async fn create(&self, job_id: JobId) -> Result<PathBuf> {
        let path = self.root.join(job_id.to_string());
        fs::create_dir_all(&path).await.map_err(|e| {
            Error::Execution(format!(
                "Failed to create workspace for job {}: {}",
                job_id, e
            ))
        })?;
        info!(job_id = %job_id, path = %path.display(), "Created workspace");
        Ok(path)
    }

    async fn path(&self, job_id: JobId) -> Result<PathBuf> {
        let path = self.root.join(job_id.to_string());
        if !path.exists() {
            return Err(Error::NotFound(format!(
                "Workspace for job {} not found",
                job_id
            )));
        }
        Ok(path)
    }

    async fn exists(&self, job_id: JobId) -> bool {
        self.root.join(job_id.to_string()).exists()
    }

    async fn delete(&self, job_id: JobId) -> Result<()> {
        let path = self.root.join(job_id.to_string());
        if path.exists() {
            fs::remove_dir_all(&path).await.map_err(|e| {
                Error::Execution(format!(
                    "Failed to delete workspace for job {}: {}",
                    job_id, e
                ))
            })?;
            info!(job_id = %job_id, "Deleted workspace");
        }
        Ok(())
    }

    async fn list(&self) -> Result<Vec<JobId>> {
        let mut entries = fs::read_dir(&self.root)
            .await
            .map_err(|e| Error::Execution(format!("Failed to list workspaces: {}", e)))?;

        let mut job_ids = Vec::new();
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| Error::Execution(format!("Failed to read workspace entry: {}", e)))?
        {
            if entry
                .file_type()
                .await
                .map(|ft| ft.is_dir())
                .unwrap_or(false)
            {
                if let Some(name) = entry.file_name().to_str() {
                    if let Ok(job_id) = name.parse::<JobId>() {
                        job_ids.push(job_id);
                    }
                }
            }
        }

        Ok(job_ids)
    }

    async fn size(&self, job_id: JobId) -> Result<u64> {
        let path = self.root.join(job_id.to_string());
        if !path.exists() {
            return Err(Error::NotFound(format!(
                "Workspace for job {} not found",
                job_id
            )));
        }

        let mut size = 0u64;
        let mut entries = fs::read_dir(&path)
            .await
            .map_err(|e| Error::Execution(format!("Failed to read workspace: {}", e)))?;

        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| Error::Execution(format!("Failed to read entry: {}", e)))?
        {
            let metadata = entry
                .metadata()
                .await
                .map_err(|e| Error::Execution(format!("Failed to read metadata: {}", e)))?;
            size += metadata.len();
        }

        Ok(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::ports::WorkspaceManager;
    use tempfile::tempdir;

    #[tokio::test]
    async fn create_workspace_creates_directory() {
        let dir = tempdir().unwrap();
        let manager = LocalWorkspaceManager::new(dir.path());
        let job_id = JobId::new();

        let path = manager.create(job_id).await.unwrap();
        assert!(path.exists());
        assert!(path.is_dir());
    }

    #[tokio::test]
    async fn path_returns_workspace_path() {
        let dir = tempdir().unwrap();
        let manager = LocalWorkspaceManager::new(dir.path());
        let job_id = JobId::new();

        manager.create(job_id).await.unwrap();
        let path = manager.path(job_id).await.unwrap();
        assert!(path.exists());
    }

    #[tokio::test]
    async fn path_returns_error_for_missing_workspace() {
        let dir = tempdir().unwrap();
        let manager = LocalWorkspaceManager::new(dir.path());
        let job_id = JobId::new();

        let result = manager.path(job_id).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn exists_returns_correct_value() {
        let dir = tempdir().unwrap();
        let manager = LocalWorkspaceManager::new(dir.path());
        let job_id = JobId::new();

        assert!(!manager.exists(job_id).await);
        manager.create(job_id).await.unwrap();
        assert!(manager.exists(job_id).await);
    }

    #[tokio::test]
    async fn delete_removes_workspace() {
        let dir = tempdir().unwrap();
        let manager = LocalWorkspaceManager::new(dir.path());
        let job_id = JobId::new();

        manager.create(job_id).await.unwrap();
        assert!(manager.exists(job_id).await);

        manager.delete(job_id).await.unwrap();
        assert!(!manager.exists(job_id).await);
    }

    #[tokio::test]
    async fn list_returns_all_workspaces() {
        let dir = tempdir().unwrap();
        let manager = LocalWorkspaceManager::new(dir.path());

        let job1 = JobId::new();
        let job2 = JobId::new();
        manager.create(job1).await.unwrap();
        manager.create(job2).await.unwrap();

        let list = manager.list().await.unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.contains(&job1));
        assert!(list.contains(&job2));
    }
}
