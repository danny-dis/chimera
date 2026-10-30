use super::CompiledBundle;
use crate::workflow::Plan;
use ghost_core::error::{Error, Result};
use ghost_storage::{stage_record, RecordKey, StableLock};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

fn absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => Err(Error::Validation(
            "app bundle publication target already exists".into(),
        )),
    }
}

fn directory(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    let reparse = {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    };
    #[cfg(not(windows))]
    let reparse = false;
    if !metadata.is_dir() || metadata.file_type().is_symlink() || reparse {
        return Err(Error::Validation(
            "app bundle parent must be an existing unlinked directory".into(),
        ));
    }
    Ok(())
}

/// Publish a native plan last, under a cooperating-writer lock.
/// Failed/crashed publication may retain unpublished backing inputs for inspection.
/// This is trusted-local preparation, not hostile-host isolation or crash durability.
pub fn publish_new(
    bundle: &CompiledBundle,
    parent: &Path,
    key: &str,
    base_commit: &str,
) -> Result<PathBuf> {
    if !matches!(base_commit.len(), 40 | 64)
        || !base_commit
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(Error::Validation(
            "base commit requires an exact lowercase Git object ID".into(),
        ));
    }
    let key = RecordKey::parse(key)?;
    directory(parent)?;
    let parent = parent.canonicalize()?;
    let public = parent.join(format!("{}.json", key.as_str()));
    let _lock = StableLock::try_acquire(&parent.join(format!(".{}.lock", key.as_str())))?;
    absent(&public)?;
    let backing_name = format!(".{}.inputs", key.as_str());
    let backing = parent.join(&backing_name);
    fs::create_dir(&backing)?;
    for (relative, bytes) in &bundle.files {
        let path = backing.join(relative);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        if fs::read(&path)? != *bytes {
            return Err(Error::Validation(
                "compiled input write/readback mismatch".into(),
            ));
        }
    }
    let mut manifest: serde_json::Value = serde_json::from_slice(&bundle.files["plan.json"])?;
    let nodes = manifest["nodes"]
        .as_array_mut()
        .ok_or_else(|| Error::Validation("compiled native plan has no node array".into()))?;
    for node in nodes {
        let relative = node["spec"]
            .as_str()
            .ok_or_else(|| Error::Validation("compiled native node lacks spec path".into()))?;
        node["spec"] = serde_json::Value::String(format!("{backing_name}/{relative}"));
    }
    let bytes = serde_json::to_vec_pretty(&manifest)?;
    let staged = stage_record(&parent, &key, &bytes, 2 * 1024 * 1024)?;
    let plan = Plan::load(staged.path())?;
    plan.validate_specs(base_commit)?;
    absent(&public)?;
    staged.publish()?;
    Ok(public)
}
