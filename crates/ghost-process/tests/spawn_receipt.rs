use ghost_process::{capture, CaptureReceipt, EvidenceSink, OutputLimits, Stream, Termination};
use std::io;
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::watch;
#[derive(Default)]
struct BirthSink {
    pid: Option<u32>,
    fail: bool,
    bytes: usize,
}
impl EvidenceSink for BirthSink {
    fn started(&mut self, pid: Option<u32>) -> io::Result<()> {
        self.pid = pid;
        if self.fail {
            Err(io::Error::other("birth receipt refused"))
        } else {
            Ok(())
        }
    }
    fn write_chunk(&mut self, _: Stream, bytes: &[u8]) -> io::Result<()> {
        assert!(self.pid.is_some(), "stream arrived before process identity");
        self.bytes += bytes.len();
        Ok(())
    }
    fn finish(&mut self, _: &CaptureReceipt) -> io::Result<()> {
        Ok(())
    }
}
fn child() -> Command {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--exact", "spawn_probe", "--nocapture"])
        .env("GHOST_CAPTURE_BIRTH_PROBE", "1");
    c
}
#[test]
fn spawn_probe() {
    if std::env::var_os("GHOST_CAPTURE_BIRTH_PROBE").is_some() {
        println!("actual child output");
    }
}
#[tokio::test]
async fn birth_receipt_precedes_streams_and_matches_actual_capture_pid() {
    let mut sink = BirthSink::default();
    let (_send, cancel) = watch::channel(false);
    let receipt = capture(
        &mut child(),
        Duration::from_secs(10),
        OutputLimits {
            stdout_bytes: 4096,
            stderr_bytes: 4096,
        },
        cancel,
        &mut sink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::Exited);
    assert_eq!(sink.pid, receipt.process_id);
    assert!(sink.pid.is_some());
    assert!(sink.bytes > 0);
}
#[tokio::test]
async fn failed_birth_publication_stops_owned_child_and_cannot_succeed() {
    let mut sink = BirthSink {
        fail: true,
        ..Default::default()
    };
    let (_send, cancel) = watch::channel(false);
    let receipt = capture(
        &mut child(),
        Duration::from_secs(10),
        OutputLimits {
            stdout_bytes: 4096,
            stderr_bytes: 4096,
        },
        cancel,
        &mut sink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::IoFailure);
    assert!(receipt.sink_error.is_some());
    assert!(receipt.cleanup_error.is_none());
}
#[tokio::test]
async fn pre_cancel_never_reports_a_process_birth() {
    let mut sink = BirthSink::default();
    let (_send, cancel) = watch::channel(true);
    let receipt = capture(
        &mut child(),
        Duration::from_secs(10),
        OutputLimits {
            stdout_bytes: 4096,
            stderr_bytes: 4096,
        },
        cancel,
        &mut sink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::Cancelled);
    assert!(sink.pid.is_none());
    assert!(receipt.process_id.is_none());
}
