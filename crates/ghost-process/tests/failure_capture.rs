use std::io;
use std::time::Duration;

use ghost_process::{capture, output, MemorySink, NoopSink, Termination};
use tokio::process::Command;
use tokio::sync::watch;

#[path = "failure_capture/support.rs"]
mod support;
use support::*;

#[tokio::test]
async fn timeout_after_emission_preserves_both_prefixes_and_unknown_totals() {
    let (_sender, cancel) = watch::channel(false);
    let mut sink = MemorySink::default();
    let receipt = capture(
        &mut python(EMIT_AND_WAIT),
        Duration::from_secs(3),
        limits(64, 64),
        cancel,
        &mut sink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::TimedOut);
    assert_eq!(receipt.stdout.prefix, b"{\"score\":");
    assert_eq!(receipt.stderr.prefix, b"evidence\n");
    assert_eq!(sink.stdout, receipt.stdout.prefix);
    assert_eq!(sink.stderr, receipt.stderr.prefix);
    assert!(sink.finished);
    assert!(receipt.process_id.is_some());
    assert!(receipt.status.is_some() && receipt.cleanup_error.is_none());
    assert_certainty(&receipt.stdout);
    assert_certainty(&receipt.stderr);
    assert_eq!(
        receipt.stdout.observed_bytes,
        receipt.stdout.prefix.len() as u64
    );
}

#[tokio::test]
async fn cancellation_after_emission_retains_both_prefixes() {
    let (sender, cancel) = watch::channel(false);
    let (evidence, mut progress) = watch::channel(false);
    let mut sink = SignallingSink {
        memory: MemorySink::default(),
        ready: evidence,
    };
    let mut command = python(EMIT_AND_WAIT);
    let cancellation = async {
        ready(&mut progress).await;
        sender.send(true).unwrap();
    };
    let (receipt, ()) = tokio::join!(
        capture(
            &mut command,
            Duration::from_secs(10),
            limits(64, 64),
            cancel,
            &mut sink
        ),
        cancellation,
    );
    assert_eq!(receipt.termination, Termination::Cancelled);
    assert!(receipt.status.is_some() && receipt.cleanup_error.is_none());
    assert_eq!(receipt.stdout.prefix, b"{\"score\":");
    assert_eq!(receipt.stderr.prefix, b"evidence\n");
    assert_certainty(&receipt.stdout);
    assert_certainty(&receipt.stderr);
    assert!(sink.memory.finished);
}

#[tokio::test]
async fn overflow_retains_bounded_prefix_without_inventing_final_count() {
    let receipt = run(
        "import os,time\nos.write(1,b'abcdefgh')\ntime.sleep(60)",
        limits(4, 3),
    )
    .await;
    assert_eq!(receipt.termination, Termination::OutputLimit);
    assert!(receipt.status.is_some() && receipt.cleanup_error.is_none());
    assert_eq!(receipt.stdout.prefix, b"abcd");
    assert!(receipt.stdout.observed_bytes > 4);
    assert_certainty(&receipt.stdout);
    assert!(!receipt.stdout.complete);
    assert!(receipt.stderr.prefix.len() <= 3);
    let error = receipt.error.unwrap().to_string();
    assert!(error.contains("stdout") && error.contains('4'));
}

#[tokio::test]
async fn normal_and_nonzero_exits_have_complete_binary_streams() {
    for code in [0, 7] {
        let script = format!("import os,sys\nos.write(1,b'\\x00A\\xff')\nos.write(2,b'\\x01B\\xfe')\nsys.exit({code})");
        let receipt = run(&script, limits(3, 3)).await;
        assert_eq!(receipt.termination, Termination::Exited);
        assert_eq!(receipt.status.unwrap().code(), Some(code));
        for stream in [&receipt.stdout, &receipt.stderr] {
            assert!(stream.eof && stream.complete);
            assert_eq!(stream.observed_bytes, 3);
            assert_eq!(stream.total_bytes, Some(3));
        }
        assert_eq!(receipt.stdout.prefix, [0, b'A', 255]);
        assert_eq!(receipt.stderr.prefix, [1, b'B', 254]);
        assert!(receipt.error.is_none() && receipt.sink_error.is_none());
    }
}

#[tokio::test]
async fn simultaneous_large_streams_do_not_deadlock() {
    let receipt = run(
        "import os,threading\ndef emit(fd,byte):\n    for _ in range(64):\n        os.write(fd,byte*4096)\nt=threading.Thread(target=emit,args=(2,b'e'))\nt.start()\nemit(1,b'o')\nt.join()",
        limits(262144, 262144),
    ).await;
    assert_eq!(receipt.termination, Termination::Exited);
    assert_eq!(receipt.stdout.prefix, vec![b'o'; 262144]);
    assert_eq!(receipt.stderr.prefix, vec![b'e'; 262144]);
    assert!(receipt.stdout.complete && receipt.stderr.complete);
}

#[tokio::test]
async fn spawn_failure_has_no_pid_or_invented_counts() {
    let (_sender, cancel) = watch::channel(false);
    let mut sink = MemorySink::default();
    let mut command = Command::new(
        std::env::temp_dir()
            .join("ghost-missing-executable-r7a")
            .join("missing"),
    );
    let receipt = capture(
        &mut command,
        Duration::from_secs(1),
        limits(4, 4),
        cancel,
        &mut sink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::SpawnFailed);
    assert!(receipt.process_id.is_none() && receipt.status.is_none());
    assert!(receipt.error.is_some());
    assert_eq!(receipt.stdout.observed_bytes, 0);
    assert_eq!(receipt.stdout.total_bytes, None);
    assert!(!receipt.stdout.complete);
    assert!(sink.finished);
}

#[tokio::test]
async fn already_cancelled_request_does_not_spawn() {
    let (_sender, cancel) = watch::channel(true);
    let receipt = capture(
        &mut python("raise Exception('must not run')"),
        Duration::from_secs(1),
        limits(4, 4),
        cancel,
        &mut NoopSink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::Cancelled);
    assert!(receipt.process_id.is_none() && receipt.status.is_none());
    assert_eq!(receipt.stdout.total_bytes, None);
}

#[tokio::test]
async fn closed_false_cancellation_channel_does_not_cancel() {
    let (sender, cancel) = watch::channel(false);
    drop(sender);
    let receipt = capture(
        &mut python(""),
        Duration::from_secs(10),
        limits(0, 0),
        cancel,
        &mut NoopSink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::Exited);
    assert_eq!(receipt.stdout.total_bytes, Some(0));
}

#[tokio::test]
async fn sink_chunk_failure_returns_io_failure_with_retained_prefix() {
    let (_sender, cancel) = watch::channel(false);
    let mut sink = FailingSink {
        fail_chunk: true,
        finished: false,
    };
    let receipt = capture(
        &mut python(EMIT_AND_WAIT),
        Duration::from_secs(10),
        limits(64, 64),
        cancel,
        &mut sink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::IoFailure);
    assert!(receipt
        .sink_error
        .unwrap()
        .to_string()
        .contains("chunk failed"));
    assert!(!receipt.stdout.prefix.is_empty() || !receipt.stderr.prefix.is_empty());
    assert!(sink.finished);
}

#[tokio::test]
async fn sink_completion_failure_is_not_success() {
    let (_sender, cancel) = watch::channel(false);
    let mut sink = FailingSink {
        fail_chunk: false,
        finished: false,
    };
    let receipt = capture(
        &mut python(""),
        Duration::from_secs(10),
        limits(4, 4),
        cancel,
        &mut sink,
    )
    .await;
    assert_eq!(receipt.termination, Termination::IoFailure);
    assert!(receipt.status.unwrap().success());
    assert!(receipt
        .sink_error
        .unwrap()
        .to_string()
        .contains("flush failed"));
    assert!(sink.finished);
}

#[tokio::test]
async fn dropping_capture_future_keeps_caller_owned_evidence_without_finishing() {
    let (_sender, cancel) = watch::channel(false);
    let (evidence, mut progress) = watch::channel(false);
    let mut sink = SignallingSink {
        memory: MemorySink::default(),
        ready: evidence,
    };
    let mut command = python(EMIT_AND_WAIT);
    let mut future = Box::pin(capture(
        &mut command,
        Duration::from_secs(30),
        limits(64, 64),
        cancel,
        &mut sink,
    ));
    tokio::select! {
        _ = ready(&mut progress) => {},
        receipt = &mut future => panic!("capture ended before drop: {receipt:?}"),
        _ = tokio::time::sleep(Duration::from_secs(10)) => panic!("no evidence received"),
    }
    drop(future);
    assert_eq!(sink.memory.stdout, b"{\"score\":");
    assert_eq!(sink.memory.stderr, b"evidence\n");
    assert!(!sink.memory.finished);
}

#[tokio::test]
async fn legacy_wrapper_preserves_nonzero_and_timeout_contracts() {
    let result = output(
        &mut python("import sys;sys.exit(7)"),
        Duration::from_secs(10),
    )
    .await
    .unwrap();
    assert_eq!(result.status.code(), Some(7));
    let error = output(&mut python(EMIT_AND_WAIT), Duration::from_secs(1))
        .await
        .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
}
