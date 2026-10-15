//! Shared bounded hashing; derived workflows are not yet accepted.
use anyhow::{ensure, Result};
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path};

pub(crate) fn file_hash(path: &Path, max: u64) -> Result<String> {
    let meta = std::fs::symlink_metadata(path)?;
    ensure!(
        meta.is_file() && !meta.file_type().is_symlink(),
        "regular evidence file required"
    );
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            meta.file_attributes() & 0x400 == 0,
            "reparse evidence unsupported"
        );
    }
    let mut reader = std::fs::File::open(path)?.take(max + 1);
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buf = [0u8; 65536];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        ensure!(bytes <= max, "file exceeds quota");
        hash.update(&buf[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}
