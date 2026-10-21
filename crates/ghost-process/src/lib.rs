mod file_output;
pub use file_output::{output_to_files, FileOutput};

use std::io;
use std::process::Output;
#[cfg(unix)]
use std::process::Stdio;
use std::time::Duration;
use tokio::process::{Child, Command};

mod capture;
mod receipt;

pub use capture::capture;
pub use receipt::{
    CaptureReceipt, EvidenceSink, MemorySink, NoopSink, Stream, StreamCapture, Termination,
};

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
    let (_sender, cancel) = tokio::sync::watch::channel(false);
    capture(command, deadline, limits, cancel, &mut NoopSink)
        .await
        .into_output()
}
