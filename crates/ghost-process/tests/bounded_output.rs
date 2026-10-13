use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ghost_process::{output, output_with_limits, OutputLimits};
use tokio::process::Command;

#[cfg(windows)]
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
#[cfg(windows)]
use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};

fn python_command() -> Command {
    Command::new(if cfg!(windows) { "python" } else { "python3" })
}

async fn run_python(script: &str, limits: OutputLimits) -> io::Result<std::process::Output> {
    let mut command = python_command();
    command.args(["-c", script]);
    output_with_limits(&mut command, Duration::from_secs(30), limits).await
}

fn limits(stdout_bytes: usize, stderr_bytes: usize) -> OutputLimits {
    OutputLimits {
        stdout_bytes,
        stderr_bytes,
    }
}

fn assert_overflow(error: io::Error, stream: &str, limit: usize) {
    assert!(
        error.to_string().contains(stream),
        "overflow error should name {stream}: {error}"
    );
    assert!(
        error.to_string().contains(&limit.to_string()),
        "overflow error should name {limit}: {error}"
    );
}

#[tokio::test]
async fn default_limit_rejects_stdout_just_over_eight_mib() {
    let mut command = python_command();
    command.args([
        "-c",
        "import sys\nchunk = b'x' * 65536\nfor _ in range(129):\n    sys.stdout.buffer.write(chunk)\nsys.stdout.buffer.flush()",
    ]);

    let error = output(&mut command, Duration::from_secs(30))
        .await
        .expect_err("default output limit must reject stdout above 8 MiB");
    assert!(
        error.to_string().contains("stdout"),
        "overflow error should name stdout: {error}"
    );
}

#[tokio::test]
async fn configurable_stdout_limit_reports_stream_and_limit() {
    let error = run_python(
        "import sys\nsys.stdout.buffer.write(b'12345')\nsys.stdout.buffer.flush()",
        limits(4, 32),
    )
    .await
    .expect_err("stdout above its configured limit must fail");

    assert_overflow(error, "stdout", 4);
}

#[tokio::test]
async fn configurable_stderr_limit_reports_stream_and_limit() {
    let error = run_python(
        "import sys\nsys.stderr.buffer.write(b'12345')\nsys.stderr.buffer.flush()",
        limits(32, 4),
    )
    .await
    .expect_err("stderr above its configured limit must fail");

    assert_overflow(error, "stderr", 4);
}

#[tokio::test]
async fn simultaneous_stdout_and_stderr_overflow_is_an_error() {
    let error = run_python(
        "import sys\nsys.stdout.buffer.write(b'12345')\nsys.stderr.buffer.write(b'67890')\nsys.stdout.buffer.flush()\nsys.stderr.buffer.flush()",
        limits(4, 4),
    )
    .await
    .expect_err("both streams above their configured limits must fail");

    assert!(
        error.to_string().contains("stdout") || error.to_string().contains("stderr"),
        "overflow should name one overflowing stream: {error}"
    );
}

#[tokio::test]
async fn exact_per_stream_limits_succeed() {
    let output = run_python(
        "import sys\nsys.stdout.buffer.write(b'abcd')\nsys.stderr.buffer.write(b'xyz')\nsys.stdout.buffer.flush()\nsys.stderr.buffer.flush()",
        limits(4, 3),
    )
    .await
    .expect("output exactly at both limits must succeed");

    assert_eq!(output.stdout, b"abcd");
    assert_eq!(output.stderr, b"xyz");
}

#[tokio::test]
async fn one_byte_over_limit_fails_without_truncation_success() {
    let error = run_python(
        "import sys\nsys.stdout.buffer.write(b'abcde')\nsys.stdout.buffer.flush()",
        limits(4, 4),
    )
    .await
    .expect_err("one byte above the limit must not return truncated success");

    assert_overflow(error, "stdout", 4);
}

#[tokio::test]
async fn zero_limits_accept_empty_output() {
    let output = run_python("", limits(0, 0))
        .await
        .expect("zero limits must accept empty streams");

    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[tokio::test]
async fn zero_stdout_limit_rejects_one_byte_output() {
    let error = run_python(
        "import sys\nsys.stdout.buffer.write(b'x')\nsys.stdout.buffer.flush()",
        limits(0, 1),
    )
    .await
    .expect_err("one stdout byte must exceed a zero stdout limit");

    assert_overflow(error, "stdout", 0);
}

#[tokio::test]
async fn zero_stderr_limit_rejects_one_byte_output() {
    let error = run_python(
        "import sys\nsys.stderr.buffer.write(b'x')\nsys.stderr.buffer.flush()",
        limits(1, 0),
    )
    .await
    .expect_err("one stderr byte must exceed a zero stderr limit");

    assert_overflow(error, "stderr", 0);
}

#[tokio::test]
async fn normal_nonzero_binary_output_is_preserved() {
    let output = run_python(
        "import sys\nsys.stdout.buffer.write(b'\\x00A\\xff')\nsys.stderr.buffer.write(b'\\x01B\\xfe')\nsys.stdout.buffer.flush()\nsys.stderr.buffer.flush()\nsys.exit(7)",
        limits(16, 16),
    )
    .await
    .expect("bounded capture must preserve a normal nonzero result");

    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout, [0, b'A', 255]);
    assert_eq!(output.stderr, [1, b'B', 254]);
}

fn marker_directory() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after the epoch")
        .as_nanos();
    let directory = std::env::temp_dir().join(format!(
        "ghost-process-bounded-output-{}-{unique}",
        std::process::id()
    ));
    fs::create_dir_all(&directory).expect("marker directory should be created");
    directory
}

#[cfg(windows)]
struct OwnedDescendantProbe {
    handle: OwnedHandle,
}

#[cfg(windows)]
impl OwnedDescendantProbe {
    fn acquire(pid: u32) -> io::Result<Self> {
        // SAFETY: pid came from the fixture's live readiness marker. SYNCHRONIZE
        // grants only wait access; this code neither opens arbitrary PIDs nor terminates one.
        let handle = unsafe { OpenProcess(0x0010_0000, 0, pid) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }

        // SAFETY: OpenProcess returned a non-null owned HANDLE. OwnedHandle closes it exactly once.
        let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
        Ok(Self { handle })
    }

    fn is_exited(&self) -> io::Result<bool> {
        // SAFETY: self.handle is a valid process SYNCHRONIZE handle owned for this probe's lifetime.
        match unsafe { WaitForSingleObject(self.handle.as_raw_handle(), 0) } {
            0 => Ok(true),
            258 => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

#[cfg(unix)]
struct OwnedDescendantProbe {
    pid: u32,
}

#[cfg(unix)]
impl OwnedDescendantProbe {
    fn acquire(pid: u32) -> io::Result<Self> {
        let probe = Self { pid };
        if probe.is_exited()? {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "descendant exited before its readiness probe was acquired",
            ));
        }
        Ok(probe)
    }

    fn is_exited(&self) -> io::Result<bool> {
        let pid = self.pid.to_string();
        let output = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", &pid])
            .output()?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let status = stdout.trim();

        if output.status.success() {
            if status.is_empty() {
                return Ok(true);
            }
            return Ok(status.starts_with('Z') || status.starts_with('X'));
        }

        if output.status.code() == Some(1) && status.is_empty() && stderr.trim().is_empty() {
            return Ok(true);
        }

        Err(io::Error::other(format!(
                "ps failed while checking descendant {}: status={:?}, stdout={stdout:?}, stderr={stderr:?}",
                self.pid,
                output.status.code(),
            )))
    }
}

async fn wait_for_exit(probe: &OwnedDescendantProbe) -> io::Result<bool> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if probe.is_exited()? {
            return Ok(true);
        }
        if Instant::now() >= deadline {
            return Ok(false);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn probe_from_ready_marker(ready: &Path) -> OwnedDescendantProbe {
    let pid = fs::read_to_string(ready)
        .expect("descendant readiness marker should be readable")
        .trim()
        .parse::<u32>()
        .expect("descendant readiness marker should contain its PID");
    OwnedDescendantProbe::acquire(pid)
        .expect("descendant should still be alive when its readiness probe is acquired")
}

fn parent_with_pipe_holding_descendant(
    ready: &Path,
    proceed: &Path,
    parent_exited: &Path,
    trigger: Option<&Path>,
    release: &Path,
    leaked: &Path,
    redirect_descendant_output: bool,
) -> Command {
    let child = r#"
from pathlib import Path
import os
import sys
import time

ready, parentpid, parent_exited, trigger, release, leaked = sys.argv[1:]
ready = Path(ready)
parent_exited = Path(parent_exited)
release = Path(release)
leaked = Path(leaked)
parentpid = int(parentpid)
deadline = time.monotonic() + 30

if os.name == "nt":
    import ctypes
    from ctypes import wintypes

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.OpenProcess.restype = wintypes.HANDLE
    kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel32.WaitForSingleObject.restype = wintypes.DWORD
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel32.CloseHandle.restype = wintypes.BOOL

    synchronize = 0x00100000
    wait_object_0 = 0
    wait_timeout = 258
    handle = kernel32.OpenProcess(synchronize, False, parentpid)
    if not handle:
        raise OSError(ctypes.get_last_error(), "OpenProcess(SYNCHRONIZE) failed")
    try:
        ready_tmp = ready.with_name(ready.name + ".tmp")
        ready_tmp.write_text(str(os.getpid()))
        ready_tmp.replace(ready)
        while time.monotonic() < deadline:
            result = kernel32.WaitForSingleObject(handle, 0)
            if result == wait_object_0:
                parent_exited.write_text("parent exited")
                break
            if result != wait_timeout:
                raise OSError(ctypes.get_last_error(), "WaitForSingleObject failed")
            time.sleep(0.01)
        else:
            raise TimeoutError("parent did not exit within 30 seconds")
    finally:
        kernel32.CloseHandle(handle)
else:
    ready_tmp = ready.with_name(ready.name + ".tmp")
    ready_tmp.write_text(str(os.getpid()))
    ready_tmp.replace(ready)
    while time.monotonic() < deadline:
        try:
            os.kill(parentpid, 0)
        except ProcessLookupError:
            parent_exited.write_text("parent exited")
            break
        time.sleep(0.01)
    else:
        raise TimeoutError("parent did not exit within 30 seconds")

if trigger != "-":
    trigger = Path(trigger)
    while not trigger.exists():
        if time.monotonic() >= deadline:
            raise TimeoutError("overflow trigger was not written within 30 seconds")
        time.sleep(0.01)
    sys.stdout.buffer.write(b"12345")
    sys.stdout.buffer.flush()

while not release.exists():
    if time.monotonic() >= deadline:
        raise TimeoutError("release marker was not written within 30 seconds")
    time.sleep(0.01)
leaked.write_text("leaked")
"#;
    let parent = r#"
import os
from pathlib import Path
import subprocess
import sys
import time

child, ready, proceed, parent_exited, trigger, release, leaked, redirect_descendant_output = sys.argv[1:]
popen_kwargs = {}
if redirect_descendant_output == "true":
    popen_kwargs["stdout"] = subprocess.DEVNULL
    popen_kwargs["stderr"] = subprocess.DEVNULL
subprocess.Popen([
    sys.executable,
    "-c",
    child,
    ready,
    str(os.getpid()),
    parent_exited,
    trigger,
    release,
    leaked,
], **popen_kwargs)
while not Path(ready).exists():
    time.sleep(0.01)
while not Path(proceed).exists():
    time.sleep(0.01)
"#;
    let trigger = trigger
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| "-".to_owned());
    let redirect_descendant_output = if redirect_descendant_output {
        "true"
    } else {
        "false"
    };
    let mut command = python_command();
    command.args([
        "-c",
        parent,
        child,
        &ready.to_string_lossy(),
        &proceed.to_string_lossy(),
        &parent_exited.to_string_lossy(),
        &trigger,
        &release.to_string_lossy(),
        &leaked.to_string_lossy(),
        redirect_descendant_output,
    ]);
    command
}

async fn waits_for_marker(path: &Path, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if path.exists() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn deadline_terminates_descendant_that_keeps_pipes_open() {
    let directory = marker_directory();
    let ready = directory.join("ready");
    let proceed = directory.join("proceed");
    let parent_exited = directory.join("parent_exited");
    let release = directory.join("release");
    let leaked = directory.join("leaked");
    let command = parent_with_pipe_holding_descendant(
        &ready,
        &proceed,
        &parent_exited,
        None,
        &release,
        &leaked,
        false,
    );

    let task = tokio::spawn(async move {
        let mut command = command;
        output(&mut command, Duration::from_secs(30)).await
    });
    assert!(
        waits_for_marker(&ready, Duration::from_secs(15)).await,
        "descendant should report readiness before the deadline is allowed to continue"
    );
    let probe = probe_from_ready_marker(&ready);
    assert!(
        !probe
            .is_exited()
            .expect("live descendant probe should be checkable before deadline cleanup"),
        "descendant should be alive before deadline cleanup"
    );
    fs::write(&proceed, "proceed").expect("proceed marker should be written");
    assert!(
        waits_for_marker(&parent_exited, Duration::from_secs(15)).await,
        "descendant must observe that the parent actually exited before deadline cleanup"
    );

    let error = task
        .await
        .expect("deadline capture task should not be cancelled")
        .expect_err("descendant holding inherited pipes should reach the deadline");
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    assert!(
        wait_for_exit(&probe)
            .await
            .expect("owned descendant exit probe should be checkable after deadline cleanup"),
        "deadline cleanup must signal the owned descendant to exit"
    );

    fs::write(&release, "release").expect("release marker should be written");
    assert!(
        !waits_for_marker(&leaked, Duration::from_secs(1)).await,
        "deadline must terminate the owned descendant before it can observe release"
    );
    let _ = fs::remove_dir_all(directory);
}

#[tokio::test]
async fn dropping_output_future_terminates_descendant_that_keeps_pipes_open() {
    let directory = marker_directory();
    let ready = directory.join("ready");
    let proceed = directory.join("proceed");
    let parent_exited = directory.join("parent_exited");
    let release = directory.join("release");
    let leaked = directory.join("leaked");
    let command = parent_with_pipe_holding_descendant(
        &ready,
        &proceed,
        &parent_exited,
        None,
        &release,
        &leaked,
        false,
    );

    let task = tokio::spawn(async move {
        let mut command = command;
        output(&mut command, Duration::from_secs(30)).await
    });
    assert!(
        waits_for_marker(&ready, Duration::from_secs(15)).await,
        "descendant should report readiness before the capture future is dropped"
    );
    let probe = probe_from_ready_marker(&ready);
    assert!(
        !probe
            .is_exited()
            .expect("live descendant probe should be checkable before future drop"),
        "descendant should be alive before the capture future is dropped"
    );
    fs::write(&proceed, "proceed").expect("proceed marker should be written");
    assert!(
        waits_for_marker(&parent_exited, Duration::from_secs(15)).await,
        "descendant must observe that the parent actually exited before the capture future is dropped"
    );

    task.abort();
    assert!(task
        .await
        .expect_err("aborted capture task should be cancelled")
        .is_cancelled());
    assert!(
        wait_for_exit(&probe)
            .await
            .expect("owned descendant exit probe should be checkable after future drop"),
        "future drop must signal the owned descendant to exit"
    );
    fs::write(&release, "release").expect("release marker should be written");
    assert!(
        !waits_for_marker(&leaked, Duration::from_secs(1)).await,
        "future drop must terminate the owned descendant before it can observe release"
    );
    let _ = fs::remove_dir_all(directory);
}

#[tokio::test]
async fn stdout_overflow_terminates_descendant_after_parent_exit() {
    let directory = marker_directory();
    let ready = directory.join("ready");
    let proceed = directory.join("proceed");
    let parent_exited = directory.join("parent_exited");
    let trigger = directory.join("trigger");
    let release = directory.join("release");
    let leaked = directory.join("leaked");
    let command = parent_with_pipe_holding_descendant(
        &ready,
        &proceed,
        &parent_exited,
        Some(&trigger),
        &release,
        &leaked,
        false,
    );

    let task = tokio::spawn(async move {
        let mut command = command;
        output_with_limits(&mut command, Duration::from_secs(30), limits(4, 32)).await
    });
    assert!(
        waits_for_marker(&ready, Duration::from_secs(15)).await,
        "descendant should report readiness before the parent is allowed to exit"
    );
    let probe = probe_from_ready_marker(&ready);
    assert!(
        !probe
            .is_exited()
            .expect("live descendant probe should be checkable before overflow cleanup"),
        "descendant should be alive before overflow cleanup"
    );
    fs::write(&proceed, "proceed").expect("proceed marker should be written");
    assert!(
        waits_for_marker(&parent_exited, Duration::from_secs(15)).await,
        "descendant must observe that the parent actually exited before emitting overflow"
    );
    fs::write(&trigger, "overflow").expect("overflow trigger marker should be written");

    let error = task
        .await
        .expect("overflow capture task should not be cancelled")
        .expect_err("descendant stdout above the configured limit must fail capture");
    assert_overflow(error, "stdout", 4);
    assert!(
        wait_for_exit(&probe)
            .await
            .expect("owned descendant exit probe should be checkable after overflow cleanup"),
        "overflow cleanup must signal the owned descendant to exit"
    );

    fs::write(&release, "release").expect("release marker should be written");
    assert!(
        !waits_for_marker(&leaked, Duration::from_secs(1)).await,
        "overflow cleanup must terminate the owned descendant before it can observe release"
    );
    let _ = fs::remove_dir_all(directory);
}

#[tokio::test]
async fn successful_capture_terminates_owned_descendant() {
    let directory = marker_directory();
    let ready = directory.join("ready");
    let proceed = directory.join("proceed");
    let parent_exited = directory.join("parent_exited");
    let release = directory.join("release");
    let leaked = directory.join("leaked");
    let mut command = parent_with_pipe_holding_descendant(
        &ready,
        &proceed,
        &parent_exited,
        None,
        &release,
        &leaked,
        true,
    );

    let task = tokio::spawn(async move { output(&mut command, Duration::from_secs(30)).await });
    assert!(
        waits_for_marker(&ready, Duration::from_secs(15)).await,
        "descendant should report readiness before successful capture is allowed to continue"
    );
    let probe = probe_from_ready_marker(&ready);
    assert!(
        !probe
            .is_exited()
            .expect("live descendant probe should be checkable before successful capture"),
        "descendant should be alive before successful capture returns"
    );
    fs::write(&proceed, "proceed").expect("proceed marker should be written");

    let output = task
        .await
        .expect("successful capture task should not be cancelled")
        .expect("parent exiting normally with descendant output redirected should succeed");
    assert!(output.status.success(), "parent should exit successfully");
    assert!(
        wait_for_exit(&probe)
            .await
            .expect("owned descendant exit probe should be checkable after successful capture"),
        "successful capture cleanup must signal the owned descendant to exit"
    );

    fs::write(&release, "release").expect("release marker should be written");
    assert!(
        !waits_for_marker(&leaked, Duration::from_secs(1)).await,
        "successful capture cleanup must terminate the owned descendant before it can observe release"
    );
    let _ = fs::remove_dir_all(directory);
}

#[test]
fn output_future_stays_compact_for_nested_consumers() {
    let mut command = Command::new("not-spawned");
    let future = output(&mut command, Duration::from_secs(30));
    let size = std::mem::size_of_val(&future);

    assert!(
        size < 32 * 1024,
        "output future is {size} bytes; expected less than 32768 bytes"
    );
}
