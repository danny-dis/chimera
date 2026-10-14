use crate::Config;
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, PartialEq)]
pub(crate) struct InputFile {
    pub path: PathBuf,
    pub bytes: u64,
    pub kind: &'static str,
    pub sha256: Option<String>,
}

pub(crate) fn validate_config(config: &Config) -> Result<()> {
    ensure!(
        config.node.is_absolute() && config.dispatcher.is_absolute(),
        "explicit absolute Node/REA paths required"
    );
    ensure!(
        config.expected_version == "6.4.0",
        "only pinned REA 6.4.0 is qualified by this adapter"
    );
    ensure!(
        (1..=300000).contains(&config.deadline_ms),
        "deadline out of range"
    );
    ensure!(
        (1..=64 * 1024 * 1024).contains(&config.stdout_bytes)
            && (1..=8 * 1024 * 1024).contains(&config.stderr_bytes),
        "output limits out of range"
    );
    ensure!(
        (64..=1024).contains(&config.heap_mb),
        "heap budget out of range"
    );
    ensure!(
        (1..=4096).contains(&config.max_files)
            && (1..=64 * 1024 * 1024).contains(&config.max_input_bytes),
        "input limits out of range"
    );
    Ok(())
}

pub(crate) fn inventory(target: &Path, config: &Config) -> Result<Vec<InputFile>> {
    let mut pending = vec![target.to_path_buf()];
    let mut files = Vec::new();
    let mut entries = 0;
    let mut total = 0_u64;
    while let Some(path) = pending.pop() {
        entries += 1;
        ensure!(entries <= config.max_files, "input entry quota exceeded");
        let metadata = fs::symlink_metadata(&path)?;
        ensure!(
            !metadata.file_type().is_symlink(),
            "symlinks are unsupported in trusted-local v0"
        );
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            ensure!(
                metadata.file_attributes() & 0x400 == 0,
                "reparse points are unsupported in trusted-local v0"
            );
        }
        if metadata.is_dir() {
            files.push(InputFile {
                path: path.strip_prefix(target)?.to_path_buf(),
                kind: "directory",
                bytes: 0,
                sha256: None,
            });
            for entry in fs::read_dir(&path)? {
                ensure!(
                    pending.len() + entries <= config.max_files,
                    "input entry quota exceeded"
                );
                pending.push(entry?.path());
            }
        } else {
            ensure!(metadata.is_file(), "special files are unsupported");
            ensure!(
                metadata.len() <= config.max_input_bytes.saturating_sub(total),
                "input byte quota exceeded"
            );
            let mut reader =
                fs::File::open(&path)?.take(config.max_input_bytes.saturating_sub(total) + 1);
            let mut hasher = Sha256::new();
            let mut count = 0_u64;
            let mut chunk = [0_u8; 65536];
            loop {
                let n = reader.read(&mut chunk)?;
                if n == 0 {
                    break;
                }
                count += n as u64;
                hasher.update(&chunk[..n]);
            }
            total += count;
            ensure!(total <= config.max_input_bytes, "input grew beyond quota");
            files.push(InputFile {
                path: path.strip_prefix(target)?.to_path_buf(),
                bytes: count,
                kind: "file",
                sha256: Some(format!("{:x}", hasher.finalize())),
            });
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

pub(crate) fn output_path(output: &Path, target: &Path) -> Result<PathBuf> {
    let parent = fs::canonicalize(output.parent().context("output has no parent")?)
        .context("output parent must exist")?;
    let output = parent.join(output.file_name().context("output has no filename")?);
    ensure!(
        !output.starts_with(target),
        "output directory cannot be inside target"
    );
    ensure!(!output.exists(), "output directory already exists");
    Ok(output)
}

pub(crate) fn atomic_write(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let staging = dir.join(format!("{name}.partial"));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staging)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(staging, dir.join(name))?;
    Ok(())
}
