use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;
use std::time::Duration;

#[derive(Debug)]
pub struct StableLock {
    _file: File,
}

impl StableLock {
    fn open(path: &Path) -> io::Result<File> {
        super::atomic::reject_link(path)?;
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
    }

    pub fn try_acquire(path: &Path) -> io::Result<Self> {
        let file = Self::open(path)?;
        file.try_lock().map_err(|e| match e {
            std::fs::TryLockError::WouldBlock => {
                io::Error::new(io::ErrorKind::WouldBlock, "record lock busy")
            }
            std::fs::TryLockError::Error(e) => e,
        })?;
        Ok(Self { _file: file })
    }

    pub async fn acquire(path: &Path, timeout: Duration) -> io::Result<Self> {
        let file = Self::open(path)?;
        let deadline = tokio::time::Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "lock deadline overflow"))?;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Self { _file: file }),
                Err(std::fs::TryLockError::WouldBlock) => {
                    if tokio::time::Instant::now() >= deadline {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "record lock acquisition timed out",
                        ));
                    }
                    tokio::time::sleep(
                        Duration::from_millis(10)
                            .min(deadline.saturating_duration_since(tokio::time::Instant::now())),
                    )
                    .await;
                }
                Err(std::fs::TryLockError::Error(e)) => return Err(e),
            }
        }
    }

    pub fn release(self) {
        drop(self);
    }
}
