use std::io;
use std::path::{Component, Path, PathBuf};

use super::{invalid, Result};

fn inspect(path: &Path) -> Result<Option<std::fs::Metadata>> {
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
                return Err(invalid("linked registry paths are not supported"));
            }
            Ok(Some(metadata))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn directory(path: &Path) -> Result<()> {
    let mut prefix = PathBuf::new();
    for component in path.components() {
        prefix.push(component.as_os_str());
        if matches!(component, Component::Prefix(_)) {
            continue;
        }
        if let Some(metadata) = inspect(&prefix)? {
            if !metadata.is_dir() {
                return Err(invalid("registry ancestor is not a directory"));
            }
        }
    }
    Ok(())
}

pub(super) fn record(path: &Path) -> Result<()> {
    if let Some(metadata) = inspect(path)? {
        if !metadata.is_file() {
            return Err(invalid("registry record is not a regular file"));
        }
    }
    Ok(())
}
