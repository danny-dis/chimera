use std::io;
use std::process::{ExitStatus, Output};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Termination {
    Exited,
    TimedOut,
    Cancelled,
    OutputLimit,
    SpawnFailed,
    IoFailure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

impl Stream {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
        }
    }
}

/// Raw evidence only: even a complete stream is not necessarily valid JSON or a valid metric.
#[derive(Debug, Default)]
pub struct StreamCapture {
    pub prefix: Vec<u8>,
    /// True only if a read actually observed EOF, not merely because the process exited.
    pub eof: bool,
    /// True only if EOF was observed and the prefix contains every observed byte.
    pub complete: bool,
    /// Bytes read from this pipe, including bytes discarded beyond the prefix limit.
    /// This is a lower bound on the final count until `total_bytes` is Some.
    pub observed_bytes: u64,
    /// Exact pipe byte count at EOF; None means UNKNOWN, including before spawn.
    pub total_bytes: Option<u64>,
}

#[derive(Debug)]
pub struct CaptureReceipt {
    pub termination: Termination,
    pub stdout: StreamCapture,
    pub stderr: StreamCapture,
    /// Observed direct-child status only; may be absent after bounded cleanup.
    pub status: Option<ExitStatus>,
    pub process_id: Option<u32>,
    pub error: Option<io::Error>,
    /// First sink write/finish error. Stream prefixes remain available in this receipt.
    pub sink_error: Option<io::Error>,
    /// Failure to kill or reap the direct child within the cleanup allowance.
    pub cleanup_error: Option<io::Error>,
}

impl CaptureReceipt {
    pub(crate) fn new() -> Self {
        Self {
            termination: Termination::Exited,
            stdout: StreamCapture::default(),
            stderr: StreamCapture::default(),
            status: None,
            process_id: None,
            error: None,
            sink_error: None,
            cleanup_error: None,
        }
    }

    pub(crate) fn into_output(self) -> io::Result<Output> {
        if self.termination == Termination::TimedOut {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "owned subprocess deadline exceeded",
            ));
        }
        if self.termination == Termination::Cancelled {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "owned subprocess cancelled",
            ));
        }
        if let Some(error) = self.error.or(self.sink_error).or(self.cleanup_error) {
            return Err(error);
        }
        if self.termination != Termination::Exited {
            return Err(io::Error::other("owned subprocess capture failed"));
        }
        Ok(Output {
            status: self
                .status
                .ok_or_else(|| io::Error::other("child status unavailable"))?,
            stdout: self.stdout.prefix,
            stderr: self.stderr.prefix,
        })
    }
}

/// Caller-owned incremental evidence storage. Methods must be synchronous and bounded
/// in time: they run on the capture task and cannot be interrupted by its deadline.
///
/// `write_chunk` receives only accepted prefix bytes, in per-stream order. Preserve
/// them before returning (including any flush needed by your storage contract), not
/// just in `finish`: dropping the capture future does NOT call `finish`. An error may
/// have partially written a chunk; capture does not retry it. There is no terminal
/// receipt guarantee on unexpected future drop, nor a power-loss durability guarantee.
pub trait EvidenceSink: Send {
    /// Called after owned-child attachment and before stream delivery. A failure
    /// stops the owned process. It supplies an observed PID, not PID-reuse proof.
    fn started(&mut self, _process_id: Option<u32>) -> io::Result<()> {
        Ok(())
    }
    fn write_chunk(&mut self, stream: Stream, bytes: &[u8]) -> io::Result<()>;
    /// Called once on a returned receipt, even after failure, to flush completion.
    /// Inspect per-stream completeness before interpreting stored prefixes. The
    /// returned receipt (not this pre-flush snapshot) also records a finish error.
    fn finish(&mut self, receipt: &CaptureReceipt) -> io::Result<()>;
}

#[derive(Debug, Default)]
pub struct NoopSink;

impl EvidenceSink for NoopSink {
    fn write_chunk(&mut self, _: Stream, _: &[u8]) -> io::Result<()> {
        Ok(())
    }

    fn finish(&mut self, _: &CaptureReceipt) -> io::Result<()> {
        Ok(())
    }
}

/// Use a fresh sink for each capture. Chunks survive capture-future cancellation.
#[derive(Debug, Default)]
pub struct MemorySink {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// Completion callback observed; does NOT mean the evidence streams are complete.
    pub finished: bool,
}

impl EvidenceSink for MemorySink {
    fn write_chunk(&mut self, stream: Stream, bytes: &[u8]) -> io::Result<()> {
        match stream {
            Stream::Stdout => self.stdout.extend_from_slice(bytes),
            Stream::Stderr => self.stderr.extend_from_slice(bytes),
        }
        Ok(())
    }

    fn finish(&mut self, _: &CaptureReceipt) -> io::Result<()> {
        self.finished = true;
        Ok(())
    }
}
