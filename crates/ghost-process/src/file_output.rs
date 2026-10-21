//! File-backed sibling of bounded capture; same owned-process guards.
use crate::{prepare, OutputLimits, ProcessGuard};
use std::{io, path::Path, process::{ExitStatus, Stdio}, time::Duration};
use tokio::{io::{AsyncRead, AsyncReadExt, AsyncWriteExt}, process::Command};

#[derive(Debug)]
pub struct FileOutput {
    pub status: ExitStatus,
    pub stdout_bytes: u64,
    pub stderr_bytes: u64,
}

async fn copy_bounded<R: AsyncRead + Unpin>(mut reader: R, mut file: tokio::fs::File, limit: usize, stream: &str) -> io::Result<u64> {
    let mut chunk = vec![0u8; 65536];
    let mut bytes = 0usize;
    loop {
        let n = reader.read(&mut chunk).await?;
        if n == 0 { break; }
        if n > limit.saturating_sub(bytes) {
            return Err(io::Error::other(format!("{stream} output exceeds {limit} byte limit; partial file is not complete evidence")));
        }
        file.write_all(&chunk[..n]).await?;
        bytes += n;
    }
    file.sync_all().await?;
    Ok(bytes as u64)
}

/// Capture exact bytes with constant stream buffers, quotas, deadline and owned cleanup.
/// Failed capture leaves .partial files, never complete destinations. Nonzero exits
/// retain complete diagnostics but caller must inspect status. Publication is per-file,
/// not a transaction; higher-level terminal manifests establish evidence success.
fn destination_key(path: &Path) -> io::Result<std::path::PathBuf> {
    let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    Ok(std::fs::canonicalize(parent)?.join(path.file_name().ok_or_else(||io::Error::new(io::ErrorKind::InvalidInput,"stream filename required"))?))
}
fn same_destination(a:&Path,b:&Path)->io::Result<bool> {
    #[cfg(windows)] {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Globalization::{CompareStringOrdinal,CSTR_EQUAL};
        let a=a.as_os_str().encode_wide().collect::<Vec<_>>();let b=b.as_os_str().encode_wide().collect::<Vec<_>>();
        let al=i32::try_from(a.len()).map_err(io::Error::other)?;let bl=i32::try_from(b.len()).map_err(io::Error::other)?;
        // SAFETY: live UTF-16 buffers and explicit, validated lengths; OS ordinal case table.
        let result=unsafe {CompareStringOrdinal(a.as_ptr(),al,b.as_ptr(),bl,1)};
        if result==0 {return Err(io::Error::last_os_error());}Ok(result==CSTR_EQUAL)
    }
    #[cfg(not(windows))] {Ok(a==b)}
}

pub async fn output_to_files(command: &mut Command, deadline: Duration, limits: OutputLimits, stdout: &Path, stderr: &Path) -> io::Result<FileOutput> {
    if stdout == stderr || stdout.exists() || stderr.exists() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "distinct new stream destinations required"));
    }
    let partial = |path: &Path| { let mut name = path.as_os_str().to_owned(); name.push(".partial"); std::path::PathBuf::from(name) };
    let out_partial = partial(stdout);
    let err_partial = partial(stderr);
    let paths=[stdout,stderr,out_partial.as_path(),err_partial.as_path()];
    let keys=paths.iter().map(|p|destination_key(p)).collect::<io::Result<Vec<_>>>()?;
    for i in 0..keys.len() {for j in i+1..keys.len() {if same_destination(&keys[i],&keys[j])? {
        return Err(io::Error::new(io::ErrorKind::InvalidInput,"stream final/partial paths alias; no capture started"));
    }}}

    let out = tokio::fs::OpenOptions::new().write(true).create_new(true).open(&out_partial).await?;
    let err = tokio::fs::OpenOptions::new().write(true).create_new(true).open(&err_partial).await?;
    prepare(command);
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let guard = ProcessGuard::attach(&child)?;
    let out_pipe = child.stdout.take().ok_or_else(|| io::Error::other("stdout pipe unavailable"))?;
    let err_pipe = child.stderr.take().ok_or_else(|| io::Error::other("stderr pipe unavailable"))?;
    let capture = async {
        let (status, stdout_bytes, stderr_bytes) = tokio::try_join!(child.wait(), copy_bounded(out_pipe, out, limits.stdout_bytes, "stdout"), copy_bounded(err_pipe, err, limits.stderr_bytes, "stderr"))?;
        Ok::<_, io::Error>(FileOutput { status, stdout_bytes, stderr_bytes })
    };
    let result = tokio::time::timeout(deadline, capture).await.map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "owned subprocess deadline exceeded; partial files are not complete evidence"))??;
    drop(guard);
    // Hard-link publication fails if a concurrent writer created the destination.
    // Unlike rename on Unix, it never replaces existing evidence. Same-directory files.
    std::fs::hard_link(&out_partial, stdout)?;
    std::fs::hard_link(&err_partial, stderr)?;
    std::fs::remove_file(out_partial)?;
    std::fs::remove_file(err_partial)?;
    Ok(result)
}
