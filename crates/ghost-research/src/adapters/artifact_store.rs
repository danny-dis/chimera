use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use ghost_storage::{read_record, stage_record, RecordKey, StableLock};

use super::paths::validate_path;
use crate::evidence::ArtifactRef;
use crate::identity::artifact_digest;
use crate::ports::ArtifactStore;

/// Bounded, logically immutable blobs on a trusted cooperative filesystem.
/// Locks coordinate writers; path checks do not defend against hostile races.
/// Successful publication makes no hardware power-loss durability promise.
#[derive(Debug)]
pub struct FileArtifactStore {
    root: PathBuf,
    max_bytes: usize,
}

impl FileArtifactStore {
    pub fn open(root: impl AsRef<Path>, max_bytes: usize) -> io::Result<Self> {
        if max_bytes == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "zero artifact byte limit",
            ));
        }
        let root = std::path::absolute(root.as_ref())?;
        validate_path(&root)?;
        fs::create_dir_all(&root)?;
        validate_path(&root)?;
        let root = root.canonicalize()?;
        validate_path(&root)?;
        if !root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "artifact root is not a directory",
            ));
        }
        Ok(Self { root, max_bytes })
    }

    fn key(reference: &ArtifactRef) -> io::Result<RecordKey> {
        // Digest guarantees the canonical prefix and exactly 64 lowercase hex digits.
        RecordKey::parse(&reference.digest.as_str()[7..])
    }

    fn record_path(&self, key: &RecordKey) -> PathBuf {
        self.root.join(format!("{}.json", key.as_str()))
    }

    fn verify(bytes: &[u8], reference: &ArtifactRef) -> io::Result<()> {
        if bytes.len() as u64 != reference.byte_len || artifact_digest(bytes) != reference.digest {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "artifact length or digest mismatch",
            ));
        }
        Ok(())
    }

    fn existing(&self, key: &RecordKey, reference: &ArtifactRef, bytes: &[u8]) -> io::Result<bool> {
        let path = self.record_path(key);
        validate_path(&path)?;
        match fs::symlink_metadata(&path) {
            Ok(_) => {
                let stored = self.read(reference)?;
                if stored != bytes {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "artifact bytes differ at existing digest",
                    ));
                }
                Ok(true)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }
}

impl ArtifactStore for FileArtifactStore {
    fn put(&self, bytes: &[u8]) -> io::Result<ArtifactRef> {
        if bytes.len() > self.max_bytes {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "artifact byte limit exceeded",
            ));
        }
        let reference = ArtifactRef {
            digest: artifact_digest(bytes),
            byte_len: bytes.len() as u64,
        };
        let key = Self::key(&reference)?;
        validate_path(&self.root)?;
        let lock_path = self.root.join(format!(".{}.lock", key.as_str()));
        validate_path(&lock_path)?;
        let _lock = StableLock::try_acquire(&lock_path)?;
        if self.existing(&key, &reference, bytes)? {
            return Ok(reference);
        }
        // stage_record flushes and syncs the staging file before returning.
        let staged = stage_record(&self.root, &key, bytes, self.max_bytes)?;
        validate_path(staged.path())?;
        let file = File::open(staged.path())?;
        if !file.metadata()?.is_file() || file.metadata()?.len() != reference.byte_len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "staged artifact length mismatch",
            ));
        }
        let mut staged_bytes = Vec::new();
        file.take(reference.byte_len.saturating_add(1))
            .read_to_end(&mut staged_bytes)?;
        Self::verify(&staged_bytes, &reference)?;
        // Never use rename's replacement behavior, even for a corrupt destination.
        if self.existing(&key, &reference, bytes)? {
            return Ok(reference);
        }
        staged.publish()?;
        Ok(reference)
    }

    fn read(&self, reference: &ArtifactRef) -> io::Result<Vec<u8>> {
        let byte_len = usize::try_from(reference.byte_len)
            .ok()
            .filter(|len| *len <= self.max_bytes)
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "artifact byte limit exceeded")
            })?;
        let key = Self::key(reference)?;
        let path = self.record_path(&key);
        validate_path(&path)?;
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_file() || metadata.len() != reference.byte_len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "artifact is not a regular file of the referenced length",
            ));
        }
        let bytes = read_record(&self.root, &key, byte_len)?;
        Self::verify(&bytes, reference)?;
        Ok(bytes)
    }
}
