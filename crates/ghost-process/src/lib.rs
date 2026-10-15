mod file_output;
pub use file_output::{output_to_files, FileOutput};

use std::io;
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, Command};

#[cfg(windows)]
mod windows;

pub fn prepare(command: &mut Command) {
    command.kill_on_drop(true);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.as_std_mut().process_group(0);
    }
}

pub struct ProcessGuard {
    #[cfg(windows)]
    job: Option<std::os::windows::io::OwnedHandle>,
    #[cfg(unix)]
    group: Option<u32>,
}

impl ProcessGuard {
    pub fn attach(child: &Child) -> io::Result<Self> {
        #[cfg(windows)]
        {
            Ok(Self {
                job: Some(windows::attach(child)?),
            })
        }
        #[cfg(unix)]
        {
            Ok(Self {
                group: Some(
                    child
                        .id()
                        .ok_or_else(|| io::Error::other("child already exited"))?,
                ),
            })
        }
    }

    pub fn terminate(&mut self) {
        #[cfg(windows)]
        {
            self.job.take();
        }
        #[cfg(unix)]
        if let Some(group) = self.group.take() {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", "--", &format!("-{group}")])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

impl Drop for ProcessGuard {
    fn drop(&mut self) {
        self.terminate();
    }
}

pub struct AbortGuard(tokio::task::AbortHandle);

impl AbortGuard {
    pub fn new(handle: tokio::task::AbortHandle) -> Self {
        Self(handle)
    }
}

impl Drop for AbortGuard {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub struct OutputLimits {
    pub stdout_bytes: usize,
    pub stderr_bytes: usize,
}

impl Default for OutputLimits {
    fn default() -> Self {
        Self {
            stdout_bytes: 8 * 1024 * 1024,
            stderr_bytes: 8 * 1024 * 1024,
        }
    }
}

pub async fn output(command: &mut Command, deadline: Duration) -> io::Result<Output> {
    output_with_limits(command, deadline, OutputLimits::default()).await
}

pub async fn output_with_limits(
    command: &mut Command,
    deadline: Duration,
    limits: OutputLimits,
) -> io::Result<Output> {
    prepare(command);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let guard = ProcessGuard::attach(&child)?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("stdout pipe unavailable"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| io::Error::other("stderr pipe unavailable"))?;
    let capture = async {
        let (status, stdout, stderr) = tokio::try_join!(
            child.wait(),
            read_bounded(stdout, limits.stdout_bytes, "stdout"),
            read_bounded(stderr, limits.stderr_bytes, "stderr"),
        )?;
        Ok(Output {
            status,
            stdout,
            stderr,
        })
    };
    let result = tokio::time::timeout(deadline, capture).await.map_err(|_| {
        io::Error::new(
            io::ErrorKind::TimedOut,
            "owned subprocess deadline exceeded",
        )
    })?;
    drop(guard);
    result
}

async fn read_bounded<R>(mut reader: R, limit: usize, stream: &'static str) -> io::Result<Vec<u8>>
where
    R: AsyncRead + Unpin,
{
    const CHUNK_BYTES: usize = 64 * 1024;
    let mut output = Vec::new();
    let mut chunk = vec![0_u8; CHUNK_BYTES];

    loop {
        let read = reader.read(&mut chunk).await?;
        if read == 0 {
            return Ok(output);
        }

        if read > limit.saturating_sub(output.len()) {
            return Err(io::Error::other(format!(
                "{stream} output exceeds {limit} byte limit"
            )));
        }

        output.extend_from_slice(&chunk[..read]);
    }
}
