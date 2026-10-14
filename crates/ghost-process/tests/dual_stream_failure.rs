use std::time::Duration;

use ghost_process::{capture, MemorySink, OutputLimits, StreamCapture, Termination};
use tokio::process::Command;
use tokio::sync::watch;

const STDOUT_MARKER: &[u8] = b"stdout-marker";
const STDERR_MARKER: &[u8] = b"stderr-marker";

fn check_count(stream: &StreamCapture) {
    assert!(stream.prefix.len() <= 32);
    assert_eq!(
        stream.total_bytes,
        stream.eof.then_some(stream.observed_bytes)
    );
    assert_eq!(
        stream.complete,
        stream.eof && stream.observed_bytes == stream.prefix.len() as u64
    );
}

async fn overflow_preserves_both_streams(fd: u8) {
    // Both markers precede the overflowing write; repeated native runs exercise
    // either ready pipe winning the capture select, without timing sleeps.
    for _ in 0..24 {
        let script = format!(
            "import os\nos.write(1,b'stdout-marker')\nos.write(2,b'stderr-marker')\nos.write({fd},b'x'*4096)"
        );
        let mut command = Command::new(if cfg!(windows) { "python" } else { "python3" });
        command.args(["-c", &script]);
        let (_sender, cancel) = watch::channel(false);
        let mut sink = MemorySink::default();
        let receipt = capture(
            &mut command,
            Duration::from_secs(10),
            OutputLimits {
                stdout_bytes: 32,
                stderr_bytes: 32,
            },
            cancel,
            &mut sink,
        )
        .await;
        assert_eq!(receipt.termination, Termination::OutputLimit);
        assert!(receipt.stdout.prefix.starts_with(STDOUT_MARKER));
        assert!(receipt.stderr.prefix.starts_with(STDERR_MARKER));
        let (overflow, other, name) = if fd == 1 {
            (&receipt.stdout, &receipt.stderr, "stdout")
        } else {
            (&receipt.stderr, &receipt.stdout, "stderr")
        };
        assert_eq!(overflow.prefix.len(), 32);
        assert!(overflow.observed_bytes > 32);
        assert_eq!(other.prefix.len(), 13);
        assert!(receipt.error.as_ref().unwrap().to_string().contains(name));
        assert!(receipt.status.is_some() && receipt.cleanup_error.is_none());
        assert!(receipt.sink_error.is_none());
        check_count(&receipt.stdout);
        check_count(&receipt.stderr);
        assert_eq!(sink.stdout, receipt.stdout.prefix);
        assert_eq!(sink.stderr, receipt.stderr.prefix);
        assert!(sink.finished);
    }
}

#[tokio::test]
async fn stdout_overflow_preserves_buffered_stderr() {
    overflow_preserves_both_streams(1).await;
}

#[tokio::test]
async fn stderr_overflow_preserves_buffered_stdout() {
    overflow_preserves_both_streams(2).await;
}
