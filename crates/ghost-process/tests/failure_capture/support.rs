use std::io;
use std::time::Duration;

use ghost_process::{
    capture, CaptureReceipt, EvidenceSink, MemorySink, NoopSink, OutputLimits, Stream,
};
use tokio::process::Command;
use tokio::sync::watch;

pub(super) const EMIT_AND_WAIT: &str =
    "import os,time\nos.write(1,b'{\"score\":')\nos.write(2,b'evidence\\n')\ntime.sleep(60)";

pub(super) fn python(script: &str) -> Command {
    let mut command = Command::new(if cfg!(windows) { "python" } else { "python3" });
    command.args(["-c", script]);
    command
}

pub(super) fn limits(stdout_bytes: usize, stderr_bytes: usize) -> OutputLimits {
    OutputLimits {
        stdout_bytes,
        stderr_bytes,
    }
}

pub(super) async fn run(script: &str, limits: OutputLimits) -> CaptureReceipt {
    let (_sender, cancel) = watch::channel(false);
    capture(
        &mut python(script),
        Duration::from_secs(10),
        limits,
        cancel,
        &mut NoopSink,
    )
    .await
}

pub(super) struct SignallingSink {
    pub memory: MemorySink,
    pub ready: watch::Sender<bool>,
}

impl EvidenceSink for SignallingSink {
    fn write_chunk(&mut self, stream: Stream, bytes: &[u8]) -> io::Result<()> {
        self.memory.write_chunk(stream, bytes)?;
        if !self.memory.stdout.is_empty() && !self.memory.stderr.is_empty() {
            let _ = self.ready.send(true);
        }
        Ok(())
    }

    fn finish(&mut self, receipt: &CaptureReceipt) -> io::Result<()> {
        self.memory.finish(receipt)
    }
}

pub(super) async fn ready(receiver: &mut watch::Receiver<bool>) {
    tokio::time::timeout(Duration::from_secs(10), async {
        while !*receiver.borrow_and_update() {
            receiver
                .changed()
                .await
                .expect("evidence sender must stay alive");
        }
    })
    .await
    .expect("both evidence streams must arrive");
}

pub(super) fn assert_certainty(stream: &ghost_process::StreamCapture) {
    assert_eq!(
        stream.total_bytes,
        stream.eof.then_some(stream.observed_bytes)
    );
    assert_eq!(
        stream.complete,
        stream.eof && stream.observed_bytes == stream.prefix.len() as u64
    );
}

pub(super) struct FailingSink {
    pub fail_chunk: bool,
    pub finished: bool,
}

impl EvidenceSink for FailingSink {
    fn write_chunk(&mut self, _: Stream, _: &[u8]) -> io::Result<()> {
        if self.fail_chunk {
            Err(io::Error::other("chunk failed"))
        } else {
            Ok(())
        }
    }
    fn finish(&mut self, _: &CaptureReceipt) -> io::Result<()> {
        self.finished = true;
        if self.fail_chunk {
            Ok(())
        } else {
            Err(io::Error::other("flush failed"))
        }
    }
}
