use anyhow::{Context, Result};
use std::fs::{self, File, OpenOptions};
use std::path::Path;

#[derive(Debug)]
pub(crate) struct SchedulerAuthority {
    _file: File,
}

impl SchedulerAuthority {
    pub(crate) fn acquire(job_store_root: &Path) -> Result<Self> {
        fs::create_dir_all(job_store_root)
            .with_context(|| format!("cannot create job store {}", job_store_root.display()))?;
        let path = job_store_root.join(".scheduler-authority.lock");
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .with_context(|| format!("cannot open scheduler authority {}", path.display()))?;
        file.try_lock().map_err(|error| {
            anyhow::anyhow!(
                "cannot acquire scheduler authority for {}: {}",
                job_store_root.display(),
                error
            )
        })?;
        Ok(Self { _file: file })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestRoot(PathBuf);

    impl TestRoot {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            Self(std::env::temp_dir().join(format!(
                "ghost-scheduler-authority-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            )))
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn second_authority_for_same_store_fails() {
        let root = TestRoot::new();
        let _first = SchedulerAuthority::acquire(&root.0).unwrap();
        let error = SchedulerAuthority::acquire(&root.0).unwrap_err();
        assert!(error
            .to_string()
            .contains("cannot acquire scheduler authority"));
    }

    #[test]
    fn released_authority_can_be_acquired_without_removing_lock_file() {
        let root = TestRoot::new();
        fs::create_dir_all(&root.0).unwrap();
        let lock_path = root.0.join(".scheduler-authority.lock");
        fs::write(&lock_path, b"persistent lock file").unwrap();
        let first = SchedulerAuthority::acquire(&root.0).unwrap();
        drop(first);
        assert!(lock_path.exists());
        let second = SchedulerAuthority::acquire(&root.0).unwrap();
        drop(second);
        assert_eq!(fs::read(&lock_path).unwrap(), b"persistent lock file");
    }
}
