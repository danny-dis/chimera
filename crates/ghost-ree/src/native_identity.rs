use anyhow::{ensure, Result};
use std::path::Path;

#[cfg(windows)]
pub(super) fn file_identity(path: &Path) -> Result<(u64, u64)> {
    use std::{fs::File, mem::MaybeUninit, os::windows::io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
    };
    let file = File::open(path)?;
    let mut information = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    // SAFETY: the borrowed file handle stays live; success initializes the complete output structure.
    let information = unsafe {
        if GetFileInformationByHandle(file.as_raw_handle() as _, information.as_mut_ptr()) == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        information.assume_init()
    };
    let index =
        (u64::from(information.nFileIndexHigh) << 32) | u64::from(information.nFileIndexLow);
    ensure!(index != 0, "file identity unavailable for native scope");
    Ok((u64::from(information.dwVolumeSerialNumber), index))
}

#[cfg(unix)]
pub(super) fn file_identity(path: &Path) -> Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::File::open(path)?.metadata()?;
    ensure!(
        metadata.ino() != 0,
        "file identity unavailable for native scope"
    );
    Ok((metadata.dev(), metadata.ino()))
}

#[cfg(not(any(windows, unix)))]
pub(super) fn file_identity(_: &Path) -> Result<(u64, u64)> {
    anyhow::bail!("native file identity unsupported on this host")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_file_identity_distinguishes_copies_from_hardlinks() {
        let directory = tempfile::tempdir().unwrap();
        let original = directory.path().join("original");
        let alias = directory.path().join("alias");
        let copied = directory.path().join("copied");
        std::fs::write(&original, b"identical bytes").unwrap();
        std::fs::hard_link(&original, &alias).unwrap();
        std::fs::copy(&original, &copied).unwrap();
        assert_eq!(
            file_identity(&original).unwrap(),
            file_identity(&alias).unwrap()
        );
        assert_ne!(
            file_identity(&original).unwrap(),
            file_identity(&copied).unwrap()
        );
    }
}
