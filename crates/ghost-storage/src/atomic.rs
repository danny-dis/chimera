use crate::RecordKey;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn reject_link(path: &Path) -> io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) => {
            #[cfg(windows)]
            let reparse = {
                use std::os::windows::fs::MetadataExt;
                metadata.file_attributes() & 0x400 != 0
            };
            #[cfg(not(windows))]
            let reparse = false;
            if metadata.file_type().is_symlink() || reparse {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "linked storage paths are not supported",
                ));
            }
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

fn validate_root(root: &Path) -> io::Result<()> {
    reject_link(root)?;
    std::fs::create_dir_all(root)?;
    reject_link(root)?;
    if !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "record root is not a directory",
        ));
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub struct StagedRecord {
    root: PathBuf,
    temporary: PathBuf,
    destination: PathBuf,
}

impl StagedRecord {
    pub fn path(&self) -> &Path {
        &self.temporary
    }

    pub fn destination(&self) -> &Path {
        &self.destination
    }

    pub fn publish(&self) -> io::Result<()> {
        reject_link(&self.root)?;
        reject_link(&self.destination)?;
        std::fs::rename(&self.temporary, &self.destination)?;
        if let Ok(dir) = File::open(&self.root) {
            let _ = dir.sync_all();
        }
        Ok(())
    }
}

impl AsRef<Path> for StagedRecord {
    fn as_ref(&self) -> &Path {
        &self.temporary
    }
}

impl Drop for StagedRecord {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.temporary);
    }
}

pub fn stage_record(
    root: &Path,
    key: &RecordKey,
    bytes: &[u8],
    limit: usize,
) -> io::Result<StagedRecord> {
    if bytes.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "record byte limit exceeded",
        ));
    }
    validate_root(root)?;
    let temporary = root.join(format!(
        ".{}.{}.{}.{}.tmp",
        key.as_str(),
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    stage_named(root, key, bytes, temporary)
}

fn stage_named(
    root: &Path,
    key: &RecordKey,
    bytes: &[u8],
    temporary: PathBuf,
) -> io::Result<StagedRecord> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let staged = StagedRecord {
        root: root.to_owned(),
        temporary,
        destination: root.join(format!("{}.json", key.as_str())),
    };
    file.write_all(bytes)?;
    file.flush()?;
    file.sync_all()?;
    Ok(staged)
}

pub fn read_record(root: &Path, key: &RecordKey, limit: usize) -> io::Result<Vec<u8>> {
    reject_link(root)?;
    let path = root.join(format!("{}.json", key.as_str()));
    reject_link(&path)?;
    let file = File::open(path)?;
    if file.metadata()?.len() > limit as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "record byte limit exceeded",
        ));
    }
    let cap = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    let mut bytes = Vec::new();
    file.take(cap).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "record byte limit exceeded",
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collision_never_deletes_foreign_temp() {
        let root = tempfile::tempdir().unwrap();
        let key = RecordKey::parse("study-001").unwrap();
        let collision = root.path().join(".study-001.collision.tmp");
        std::fs::write(&collision, b"foreign evidence").unwrap();
        assert_eq!(
            stage_named(root.path(), &key, b"replacement", collision.clone())
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(std::fs::read(&collision).unwrap(), b"foreign evidence");
    }
}
