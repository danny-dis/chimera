#![allow(dead_code)]

use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

const MAX_STDOUT_BYTES: usize = 64 * 1024;

pub struct OwnedChild {
    child: Child,
    lines: Receiver<io::Result<Option<String>>>,
    deadline: Instant,
    output: String,
}

impl OwnedChild {
    pub fn spawn(command: &mut Command, timeout: Duration) -> io::Result<Self> {
        let deadline = Instant::now().checked_add(timeout).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "child deadline overflow")
        })?;
        let (sender, lines) = mpsc::channel();
        let mut owned = Self {
            child: command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()?,
            lines,
            deadline,
            output: String::new(),
        };
        let stdout = owned.child.stdout.take().expect("piped child stdout");
        std::thread::spawn(move || {
            // Even a child that never emits a newline cannot allocate an unbounded line.
            let mut reader = BufReader::new(stdout.take((MAX_STDOUT_BYTES + 1) as u64));
            let mut total = 0;
            loop {
                let mut line = String::new();
                let message = match reader.read_line(&mut line) {
                    Ok(0) => Ok(None),
                    Ok(bytes) => {
                        total += bytes;
                        if total > MAX_STDOUT_BYTES {
                            Err(io::Error::new(
                                io::ErrorKind::InvalidData,
                                "child stdout limit exceeded",
                            ))
                        } else {
                            Ok(Some(line))
                        }
                    }
                    Err(error) => Err(error),
                };
                let done = !matches!(&message, Ok(Some(_)));
                if sender.send(message).is_err() || done {
                    break;
                }
            }
        });
        Ok(owned)
    }

    fn remaining(&self) -> io::Result<Duration> {
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|remaining| !remaining.is_zero())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("child deadline exceeded; stdout: {}", self.output),
                )
            })
    }

    fn next_line(&mut self) -> io::Result<Option<String>> {
        let line = self
            .lines
            .recv_timeout(self.remaining()?)
            .map_err(|error| {
                io::Error::new(
                    match error {
                        mpsc::RecvTimeoutError::Timeout => io::ErrorKind::TimedOut,
                        mpsc::RecvTimeoutError::Disconnected => io::ErrorKind::UnexpectedEof,
                    },
                    format!("child stdout {error}; captured: {}", self.output),
                )
            })??;
        if let Some(line) = &line {
            self.output.push_str(line);
        }
        Ok(line)
    }

    pub fn wait_for_line(&mut self, expected: &str) -> io::Result<()> {
        while let Some(line) = self.next_line()? {
            if line.trim() == expected {
                return Ok(());
            }
        }
        Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            format!("child exited before {expected}; stdout: {}", self.output),
        ))
    }

    pub fn release(&mut self) -> io::Result<()> {
        self.remaining()?;
        self.child
            .stdin
            .take()
            .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "child stdin already closed"))?
            .write_all(b"go\n")
    }

    pub fn finish(&mut self) -> io::Result<(ExitStatus, String)> {
        self.child.stdin.take();
        while self.next_line()?.is_some() {}
        loop {
            let remaining = self.remaining()?;
            if let Some(status) = self.child.try_wait()? {
                return Ok((status, std::mem::take(&mut self.output)));
            }
            std::thread::sleep(remaining.min(Duration::from_millis(10)));
        }
    }
}

impl Drop for OwnedChild {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
