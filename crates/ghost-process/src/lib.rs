use std::io;
use std::process::{Output, Stdio};
use std::time::Duration;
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

pub async fn output(command: &mut Command, deadline: Duration) -> io::Result<Output> {
    prepare(command);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child = command.spawn()?;
    let guard = ProcessGuard::attach(&child)?;
    let wait = OwnedOutput {
        guard,
        wait: Box::pin(child.wait_with_output()),
    };
    tokio::time::timeout(deadline, wait).await.map_err(|_| {
        io::Error::new(
            io::ErrorKind::TimedOut,
            "owned subprocess deadline exceeded",
        )
    })?
}

struct OwnedOutput<F> {
    guard: ProcessGuard,
    wait: std::pin::Pin<Box<F>>,
}

impl<F: std::future::Future<Output = io::Result<Output>>> std::future::Future for OwnedOutput<F> {
    type Output = io::Result<Output>;
    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let this = self.get_mut();
        let result = this.wait.as_mut().poll(cx);
        if result.is_ready() {
            this.guard.terminate();
        }
        result
    }
}
