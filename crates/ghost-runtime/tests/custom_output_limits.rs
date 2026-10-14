use ghost_core::error::Result;
use ghost_core::ids::{JobId, TaskId};
use ghost_core::worker::{NodeBudgets, PermissionSet, RuntimeId, WorkerRequest, WorkerResult};
use ghost_runtime::worker::custom::CustomOutputLimits;
use ghost_runtime::worker::{CustomRuntime, WorkerRuntime};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

const FIXTURE_TIMEOUT: Duration = Duration::from_secs(15);

fn limits(
    stdout_bytes: usize,
    stderr_bytes: usize,
    line_bytes: usize,
    event_log_bytes: usize,
) -> CustomOutputLimits {
    CustomOutputLimits {
        stdout_bytes,
        stderr_bytes,
        line_bytes,
        event_log_bytes,
    }
}

fn fixture(
    script: &str,
    output_limits: CustomOutputLimits,
) -> (tempfile::TempDir, CustomRuntime, WorkerRequest) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("worker.py");
    std::fs::write(&path, script).unwrap();
    let program = if cfg!(windows) { "python" } else { "python3" };
    let runtime = CustomRuntime::with_output_limits(
        HashMap::from([(
            "fixture".into(),
            (program.into(), vec![path.to_string_lossy().into_owned()]),
        )]),
        output_limits,
    );
    let request = WorkerRequest {
        task_id: TaskId::new(),
        job_id: JobId::new(),
        runtime: RuntimeId::Custom("fixture".into()),
        workspace: dir.path().to_path_buf(),
        prompt: "output quota fixture".into(),
        model: None,
        permissions: PermissionSet::default(),
        budgets: NodeBudgets::default(),
        env: HashMap::new(),
    };
    (dir, runtime, request)
}

fn event_log_path(request: &WorkerRequest) -> PathBuf {
    std::env::temp_dir().join(format!(
        "ghost-{}-{}.ndjson",
        request.job_id, request.task_id
    ))
}

async fn run(runtime: &CustomRuntime, request: WorkerRequest) -> Result<WorkerResult> {
    let (future, _handle) = runtime.spawn(request);
    tokio::time::timeout(FIXTURE_TIMEOUT, future)
        .await
        .expect("fixture exceeded its 15-second timeout")
}

fn assert_quota_error(result: Result<WorkerResult>, quota: &str) {
    let error = result.expect_err("quota-overflow fixture unexpectedly succeeded");
    assert!(
        error.to_string().contains(quota),
        "expected error mentioning {quota:?}, got {error}"
    );
}

#[tokio::test]
async fn stdout_limits_reject_exact_plus_one_and_cumulative_output() {
    for (name, script, output_limits, expected) in [
        (
            "exact",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.write('x'*12);sys.stdout.flush()\n",
            limits(12, 32, 12, 13),
            None,
        ),
        (
            "exact-plus-one",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.write('x'*13);sys.stdout.flush()\n",
            limits(12, 32, 13, 14),
            Some("stdout output"),
        ),
        (
            "cumulative-lines",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.write('aaaaa\\n'+'bbbbbb\\n');sys.stdout.flush()\n",
            limits(12, 32, 16, 32),
            Some("stdout output"),
        ),
    ] {
        let (_dir, runtime, request) = fixture(script, output_limits);
        let result = run(&runtime, request).await;
        match expected {
            Some(quota) => assert_quota_error(result, quota),
            None => assert_eq!(result.expect("exact stdout quota should succeed").exit_code, 0, "{name}"),
        }
    }
}

#[tokio::test]
async fn stderr_limits_reject_exact_plus_one_binary_and_post_stdout_eof_output() {
    for (name, script, output_limits, expected) in [
        (
            "exact",
            "import json,sys\njson.load(sys.stdin)\nsys.stderr.buffer.write(b'x'*8);sys.stderr.flush()\n",
            limits(32, 8, 32, 32),
            None,
        ),
        (
            "exact-plus-one",
            "import json,sys\njson.load(sys.stdin)\nsys.stderr.buffer.write(b'x'*9);sys.stderr.flush()\n",
            limits(32, 8, 32, 32),
            Some("stderr output"),
        ),
        (
            "binary",
            "import json,sys\njson.load(sys.stdin)\nsys.stderr.buffer.write(bytes(range(9)));sys.stderr.flush()\n",
            limits(32, 8, 32, 32),
            Some("stderr output"),
        ),
        (
            "after-stdout-eof",
            "import json,sys,time\njson.load(sys.stdin)\nsys.stdout.write('done\\n');sys.stdout.flush();sys.stdout.close()\nsys.stderr.buffer.write(b'x'*9);sys.stderr.flush()\ntime.sleep(.1)\n",
            limits(32, 8, 32, 32),
            Some("stderr output"),
        ),
    ] {
        let (_dir, runtime, request) = fixture(script, output_limits);
        let result = run(&runtime, request).await;
        match expected {
            Some(quota) => assert_quota_error(result, quota),
            None => assert_eq!(result.expect("exact stderr quota should succeed").exit_code, 0, "{name}"),
        }
    }
}

#[tokio::test]
async fn line_limits_count_delimiters_and_unterminated_eof_bytes() {
    for (name, script, output_limits, expected_log, expected_error) in [
        (
            "newline-exact",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.buffer.write(b'abcd\\n');sys.stdout.flush()\n",
            limits(32, 32, 5, 16),
            Some("abcd\n"),
            None,
        ),
        (
            "newline-exact-plus-one",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.buffer.write(b'abcde\\n');sys.stdout.flush()\n",
            limits(32, 32, 5, 16),
            None,
            Some("stdout line"),
        ),
        (
            "crlf-exact",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.buffer.write(b'abcd\\r\\n');sys.stdout.flush()\n",
            limits(32, 32, 6, 16),
            Some("abcd\n"),
            None,
        ),
        (
            "crlf-exact-plus-one",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.buffer.write(b'abcde\\r\\n');sys.stdout.flush()\n",
            limits(32, 32, 6, 16),
            None,
            Some("stdout line"),
        ),
        (
            "unterminated-eof-exact",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.write('abcde');sys.stdout.flush()\n",
            limits(32, 32, 5, 16),
            Some("abcde\n"),
            None,
        ),
        (
            "unterminated-eof-exact-plus-one",
            "import json,sys\njson.load(sys.stdin)\nsys.stdout.write('abcdef');sys.stdout.flush()\n",
            limits(32, 32, 5, 16),
            None,
            Some("stdout line"),
        ),
    ] {
        let (_dir, runtime, request) = fixture(script, output_limits);
        let result = run(&runtime, request).await;
        match expected_error {
            Some(quota) => assert_quota_error(result, quota),
            None => {
                let result = result.unwrap_or_else(|error| {
                    panic!("{name}: line at its exact quota should succeed: {error}")
                });
                assert_eq!(result.exit_code, 0, "{name}");
                assert_eq!(std::fs::read_to_string(result.event_log).unwrap(), expected_log.unwrap(), "{name}");
            }
        }
    }
}

#[tokio::test]
async fn event_log_limit_counts_the_appended_newline() {
    for (name, event_log_bytes, expected) in
        [("exact", 5, None), ("exact-plus-one", 4, Some("event log"))]
    {
        let script = "import json,sys\njson.load(sys.stdin)\nsys.stdout.buffer.write(b'abcd\\n');sys.stdout.flush()\n";
        let (_dir, runtime, request) = fixture(script, limits(32, 32, 8, event_log_bytes));
        let result = run(&runtime, request).await;
        match expected {
            Some(quota) => assert_quota_error(result, quota),
            None => assert_eq!(
                result
                    .expect("exact event log quota should succeed")
                    .exit_code,
                0,
                "{name}"
            ),
        }
    }
}

#[tokio::test]
async fn zero_limits_allow_empty_output_and_reject_one_stdout_byte() {
    let empty = "import json\njson.load(__import__('sys').stdin)\n";
    let (_dir, runtime, request) = fixture(empty, limits(0, 0, 0, 0));
    assert_eq!(run(&runtime, request).await.unwrap().exit_code, 0);

    let overflow =
        "import json,sys\njson.load(sys.stdin)\nsys.stdout.write('x');sys.stdout.flush()\n";
    let (_dir, runtime, request) = fixture(overflow, limits(0, 0, 0, 0));
    assert_quota_error(run(&runtime, request).await, "stdout output");
}

#[tokio::test]
async fn event_log_is_truncated_for_the_same_job_and_task() {
    let script =
        "import json,sys\njson.load(sys.stdin)\nsys.stdout.write('fresh\\n');sys.stdout.flush()\n";
    let (_dir, runtime, request) = fixture(script, limits(32, 32, 32, 32));
    let path = event_log_path(&request);
    std::fs::write(&path, "stale\n").unwrap();

    let result = run(&runtime, request).await.unwrap();

    assert_eq!(
        std::fs::read_to_string(result.event_log).unwrap(),
        "fresh\n"
    );
}

#[tokio::test]
async fn final_message_before_later_stdout_overflow_never_succeeds() {
    let final_line = "{\"type\":\"final\",\"message\":\"done\"}\n";
    let script = "import json,sys,time\njson.load(sys.stdin)\nsys.stdout.buffer.write(b'{\"type\":\"final\",\"message\":\"done\"}\\n');sys.stdout.flush()\ntime.sleep(.1)\nsys.stdout.buffer.write(b'x');sys.stdout.flush()\n";
    let (_dir, runtime, request) = fixture(
        script,
        limits(final_line.len(), 32, final_line.len() + 1, 128),
    );

    assert_quota_error(run(&runtime, request).await, "stdout output");
}

#[tokio::test]
async fn overflow_terminates_direct_worker_and_owned_descendant() {
    let script = "import json,subprocess,sys,time\nfrom pathlib import Path\njson.load(sys.stdin)\nPath('ready').write_text('ready')\nsubprocess.Popen([sys.executable,'-c',\"import time;from pathlib import Path;time.sleep(2);Path('descendant-late').write_text('alive')\"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)\nsys.stdout.write('x'*9);sys.stdout.flush()\ntime.sleep(2);Path('direct-late').write_text('alive')\n";
    let (dir, runtime, request) = fixture(script, limits(8, 32, 16, 32));

    assert_quota_error(run(&runtime, request).await, "stdout output");
    tokio::time::timeout(FIXTURE_TIMEOUT, async {
        while !dir.path().join("ready").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("overflow fixture never started");
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert!(
        !dir.path().join("direct-late").exists(),
        "quota failure left the direct worker alive"
    );
    assert!(
        !dir.path().join("descendant-late").exists(),
        "quota failure left an owned descendant alive"
    );
}

#[tokio::test]
async fn unterminated_stdout_over_default_line_limit_returns_error() {
    let script = "import json,sys\njson.load(sys.stdin)\nsys.stdout.write('x' * (1024 * 1024 + 1))\nsys.stdout.flush()\n";
    let (_dir, runtime, request) = fixture(script, CustomOutputLimits::default());

    assert_quota_error(run(&runtime, request).await, "stdout line");
}
