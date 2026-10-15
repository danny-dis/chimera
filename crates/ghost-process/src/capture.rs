use std::io;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStderr, ChildStdout, Command};
use tokio::sync::watch;

use crate::{
    prepare, CaptureReceipt, EvidenceSink, OutputLimits, ProcessGuard, Stream, Termination,
};

const REAP_ALLOWANCE: Duration = Duration::from_secs(2);
const FAILURE_DRAIN_ALLOWANCE: Duration = Duration::from_millis(100);
const FAILURE_CHUNKS_PER_STREAM: usize = 64;
const CHUNK_BYTES: usize = 64 * 1024;

/// Capture individually bounded raw prefixes from both streams without detached drains.
/// A nonzero child exit is `Exited`, not a capture failure. The deadline covers pipe
/// draining too, including inherited pipes held by descendants. Failure triggers owned
/// process cleanup, at most two additional seconds waiting for the direct child,
/// then a 100ms drain capped at 64 chunks per stream while retaining the pipes.
/// Totals remain unknown unless EOF is actually observed. Synchronous sink calls
/// must not block; the cleanup time budget cannot preempt caller sink code.
/// Existing process-group/job supervision is not a descendant-security sandbox.
///
/// A true cancellation value is sticky once observed. Closing a false channel does
/// not cancel. Unexpected future drop leaves accepted chunks in the caller's sink,
/// but produces no terminal receipt or guaranteed final EOF/counts.
pub async fn capture(
    command: &mut Command,
    deadline: Duration,
    limits: OutputLimits,
    mut cancel: watch::Receiver<bool>,
    sink: &mut dyn EvidenceSink,
) -> CaptureReceipt {
    let mut receipt = CaptureReceipt::new();
    if *cancel.borrow_and_update() {
        receipt.termination = Termination::Cancelled;
        return finish(receipt, sink);
    }
    let timeout = tokio::time::sleep(deadline);
    tokio::pin!(timeout);
    prepare(command);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            receipt.termination = Termination::SpawnFailed;
            receipt.error = Some(error);
            return finish(receipt, sink);
        }
    };
    receipt.process_id = child.id();
    let mut guard = match ProcessGuard::attach(&child) {
        Ok(guard) => guard,
        Err(error) => {
            receipt.termination = Termination::IoFailure;
            receipt.error = Some(error);
            stop(&mut child, &mut receipt).await;
            return finish(receipt, sink);
        }
    };
    if let Err(error) = sink.started(receipt.process_id) {
        receipt.termination = Termination::IoFailure;
        receipt.sink_error = Some(error);
        guard.terminate();
        stop(&mut child, &mut receipt).await;
        if let (Some(mut stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) {
            Box::pin(drain_failure(
                &mut stdout,
                &mut stderr,
                &limits,
                &mut receipt,
                sink,
            ))
            .await;
        }
        return finish(receipt, sink);
    }
    match (child.stdout.take(), child.stderr.take()) {
        (Some(mut stdout), Some(mut stderr)) => {
            Box::pin(drain(
                &mut child,
                &mut stdout,
                &mut stderr,
                &limits,
                cancel,
                timeout,
                &mut receipt,
                sink,
            ))
            .await;
            guard.terminate();
            if receipt.termination != Termination::Exited {
                stop(&mut child, &mut receipt).await;
                Box::pin(drain_failure(
                    &mut stdout,
                    &mut stderr,
                    &limits,
                    &mut receipt,
                    sink,
                ))
                .await;
            }
        }
        _ => {
            receipt.termination = Termination::IoFailure;
            receipt.error = Some(io::Error::other("subprocess output pipe unavailable"));
            guard.terminate();
            stop(&mut child, &mut receipt).await;
        }
    }
    finish(receipt, sink)
}

#[allow(clippy::too_many_arguments)]
async fn drain(
    child: &mut Child,
    stdout: &mut ChildStdout,
    stderr: &mut ChildStderr,
    limits: &OutputLimits,
    cancel: watch::Receiver<bool>,
    timeout: std::pin::Pin<&mut tokio::time::Sleep>,
    receipt: &mut CaptureReceipt,
    sink: &mut dyn EvidenceSink,
) {
    let cancellation = cancelled(cancel);
    tokio::pin!(cancellation);
    let mut timeout = timeout;
    let mut stdout_chunk = vec![0; CHUNK_BYTES];
    let mut stderr_chunk = vec![0; CHUNK_BYTES];
    loop {
        if receipt.status.is_some() && receipt.stdout.eof && receipt.stderr.eof {
            return;
        }
        tokio::select! {
            _ = &mut cancellation => {
                receipt.termination = Termination::Cancelled;
                return;
            }
            _ = &mut timeout => {
                receipt.termination = Termination::TimedOut;
                return;
            }
            result = child.wait(), if receipt.status.is_none() => {
                match result {
                    Ok(status) => receipt.status = Some(status),
                    Err(error) => {
                        receipt.termination = Termination::IoFailure;
                        receipt.error = Some(error);
                        return;
                    }
                }
            }
            result = stdout.read(&mut stdout_chunk), if !receipt.stdout.eof => {
                if !accept(result, &stdout_chunk, Stream::Stdout, limits.stdout_bytes, receipt, sink, false) {
                    return;
                }
            }
            result = stderr.read(&mut stderr_chunk), if !receipt.stderr.eof => {
                if !accept(result, &stderr_chunk, Stream::Stderr, limits.stderr_bytes, receipt, sink, false) {
                    return;
                }
            }
        }
    }
}

async fn drain_failure(
    stdout: &mut ChildStdout,
    stderr: &mut ChildStderr,
    limits: &OutputLimits,
    receipt: &mut CaptureReceipt,
    sink: &mut dyn EvidenceSink,
) {
    let end = tokio::time::Instant::now() + FAILURE_DRAIN_ALLOWANCE;
    let timeout = tokio::time::sleep_until(end);
    tokio::pin!(timeout);
    let mut stdout_chunk = vec![0; CHUNK_BYTES];
    let mut stderr_chunk = vec![0; CHUNK_BYTES];
    let mut stdout_reads = 0;
    let mut stderr_reads = 0;
    while (!receipt.stdout.eof && stdout_reads < FAILURE_CHUNKS_PER_STREAM)
        || (!receipt.stderr.eof && stderr_reads < FAILURE_CHUNKS_PER_STREAM)
    {
        if tokio::time::Instant::now() >= end {
            return;
        }
        tokio::select! {
            _ = &mut timeout => return,
            result = stdout.read(&mut stdout_chunk),
                if !receipt.stdout.eof && stdout_reads < FAILURE_CHUNKS_PER_STREAM => {
                stdout_reads += 1;
                if result.is_err() { stdout_reads = FAILURE_CHUNKS_PER_STREAM; }
                accept(result, &stdout_chunk, Stream::Stdout, limits.stdout_bytes, receipt, sink, true);
            }
            result = stderr.read(&mut stderr_chunk),
                if !receipt.stderr.eof && stderr_reads < FAILURE_CHUNKS_PER_STREAM => {
                stderr_reads += 1;
                if result.is_err() { stderr_reads = FAILURE_CHUNKS_PER_STREAM; }
                accept(result, &stderr_chunk, Stream::Stderr, limits.stderr_bytes, receipt, sink, true);
            }
        }
    }
}

async fn cancelled(mut cancel: watch::Receiver<bool>) {
    loop {
        if *cancel.borrow_and_update() {
            return;
        }
        if cancel.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

fn accept(
    result: io::Result<usize>,
    bytes: &[u8],
    stream: Stream,
    limit: usize,
    receipt: &mut CaptureReceipt,
    sink: &mut dyn EvidenceSink,
    preserve_failure: bool,
) -> bool {
    let count = match result {
        Ok(count) => count,
        Err(error) => {
            if !preserve_failure {
                receipt.termination = Termination::IoFailure;
                receipt.error = Some(error);
            }
            return false;
        }
    };
    let captured = match stream {
        Stream::Stdout => &mut receipt.stdout,
        Stream::Stderr => &mut receipt.stderr,
    };
    if count == 0 {
        captured.eof = true;
        captured.total_bytes = Some(captured.observed_bytes);
        captured.complete = captured.observed_bytes == captured.prefix.len() as u64;
        return true;
    }
    captured.observed_bytes = captured.observed_bytes.saturating_add(count as u64);
    let accepted = count.min(limit.saturating_sub(captured.prefix.len()));
    captured.prefix.extend_from_slice(&bytes[..accepted]);
    if accepted != 0 && receipt.sink_error.is_none() {
        if let Err(error) = sink.write_chunk(stream, &bytes[..accepted]) {
            if !preserve_failure {
                receipt.termination = Termination::IoFailure;
            }
            receipt.sink_error = Some(error);
            return false;
        }
    }
    if accepted != count && !preserve_failure {
        receipt.termination = Termination::OutputLimit;
        receipt.error = Some(io::Error::other(format!(
            "{} output exceeds {limit} byte limit",
            stream.name(),
        )));
        return false;
    }
    true
}

async fn stop(child: &mut Child, receipt: &mut CaptureReceipt) {
    if receipt.status.is_some() {
        return;
    }
    let kill_error = child.start_kill().err();
    match tokio::time::timeout(REAP_ALLOWANCE, child.wait()).await {
        Ok(Ok(status)) => receipt.status = Some(status),
        Ok(Err(error)) => {
            receipt.cleanup_error = Some(kill_error.unwrap_or(error));
        }
        Err(_) => {
            receipt.cleanup_error = Some(kill_error.unwrap_or_else(|| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    "owned subprocess reap allowance exceeded",
                )
            }));
        }
    }
}

fn finish(mut receipt: CaptureReceipt, sink: &mut dyn EvidenceSink) -> CaptureReceipt {
    if let Err(error) = sink.finish(&receipt) {
        if receipt.sink_error.is_none() {
            receipt.sink_error = Some(error);
        }
        // Preserve an earlier failure's cause, but never return a successful capture
        // when its completion evidence could not be flushed.
        if receipt.termination == Termination::Exited {
            receipt.termination = Termination::IoFailure;
        }
    }
    receipt
}
