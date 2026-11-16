use super::*;
use std::{
    ffi::c_void,
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
};

const PROBE_SCRIPT: &str = r#"
import json, os, subprocess, sys, time
from pathlib import Path
args = sys.argv[1:]
request = Path(args[args.index('--request') + 1])
config = json.loads(request.read_text())
root = request.parent
mode = config['mode']
def await_marker(path):
    end = time.monotonic() + 15
    while not path.exists():
        if time.monotonic() >= end:
            raise TimeoutError(str(path))
        time.sleep(0.01)
child = None
if mode in ('devnull', 'inherited', 'overflow'):
    child_code = ('import os,sys,time; from pathlib import Path; '
                  'ready=Path(sys.argv[1]); temporary=ready.with_suffix(".tmp"); '
                  'temporary.write_text(str(os.getpid())); temporary.replace(ready); time.sleep(30)')
    streams = {} if mode == 'inherited' else dict(
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    child = subprocess.Popen([sys.executable, '-I', '-B', '-c', child_code,
                              str(root / 'descendant.ready')], **streams)
    await_marker(root / 'descendant.ready')
    assert int((root / 'descendant.ready').read_text()) == child.pid
(root / 'ready.tmp').write_text(json.dumps({
    'root': os.getpid(), 'descendant': child.pid if child else None}))
(root / 'ready.tmp').replace(root / 'ready.json')
await_marker(root / 'proceed')
if mode == 'timeout':
    print('before-timeout', flush=True)
    print('timeout-error', file=sys.stderr, flush=True)
    time.sleep(30)
elif mode == 'overflow':
    stream = sys.stderr if config['stderr'] else sys.stdout
    stream.buffer.write(b'x' * (2 * 1024 * 1024))
    stream.flush()
else:
    print('root-exited', flush=True)
"#;

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
}

struct LiveProbe {
    role: &'static str,
    pid: u32,
    handle: OwnedHandle,
}

impl LiveProbe {
    fn acquire(role: &'static str, pid: u32) -> io::Result<Self> {
        // SAFETY: the fixture is waiting on proceed; this PID came from its
        // readiness marker. SYNCHRONIZE grants wait access only, never termination.
        let raw = unsafe { OpenProcess(0x0010_0000, 0, pid) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: OpenProcess returned a uniquely owned, valid process handle.
        let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
        let probe = Self { role, pid, handle };
        if probe.is_exited()? {
            return Err(io::Error::other("fixture exited before proceed"));
        }
        Ok(probe)
    }

    fn is_exited(&self) -> io::Result<bool> {
        // SAFETY: this owned SYNCHRONIZE handle remains valid even after PID reuse.
        match unsafe { WaitForSingleObject(self.handle.as_raw_handle(), 0) } {
            0 => Ok(true),
            258 => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

#[derive(serde::Deserialize)]
struct Ready {
    root: u32,
    descendant: Option<u32>,
}

async fn acquire_before_release(f: &Fixture, descendant: bool) -> io::Result<Vec<LiveProbe>> {
    let directory = f.request.parent().unwrap();
    let ready_path = directory.join("ready.json");
    let deadline = Instant::now() + Duration::from_secs(4);
    while !ready_path.is_file() {
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "fixture readiness deadline",
            ));
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let ready: Ready = serde_json::from_slice(&fs::read(ready_path)?).map_err(io::Error::other)?;
    if ready.descendant.is_some() != descendant {
        return Err(io::Error::other("unexpected fixture descendant readiness"));
    }
    let mut probes = vec![LiveProbe::acquire("root", ready.root)?];
    if let Some(pid) = ready.descendant {
        probes.push(LiveProbe::acquire("descendant", pid)?);
    }
    fs::write(directory.join("proceed"), b"handles-acquired")?;
    Ok(probes)
}

async fn sample_handles(probes: &[LiveProbe]) -> Vec<Value> {
    let started = Instant::now();
    loop {
        let observations: Vec<_> = probes
            .iter()
            .map(|probe| {
                let (exited, error) = match probe.is_exited() {
                    Ok(exited) => (Some(exited), None),
                    Err(error) => (None, Some(error.to_string())),
                };
                json!({"role": probe.role, "process_id": probe.pid,
                "alive_before_proceed": true, "exited": exited, "wait_error": error})
            })
            .collect();
        if observations.iter().all(|value| value["exited"] == true)
            || observations
                .iter()
                .any(|value| !value["wait_error"].is_null())
            || started.elapsed() >= Duration::from_secs(2)
        {
            return observations;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn run_observed(mode: &str, stderr: bool) -> CaptureReceipt {
    let mut f = Fixture::new(mode);
    fs::write(&f.policy.script.path, PROBE_SCRIPT).unwrap();
    f.policy.script.sha256 = digest(PROBE_SCRIPT.as_bytes());
    let bytes = serde_json::to_vec(&json!({"mode": mode, "stderr": stderr})).unwrap();
    fs::write(&f.request, &bytes).unwrap();
    f.fingerprint = digest(&bytes);
    let descendant = matches!(mode, "devnull" | "inherited" | "overflow");
    let started = Instant::now();
    let (captured, acquired) = {
        let capture = f.publish();
        tokio::pin!(capture);
        let acquired = tokio::select! {
            biased;
            _ = &mut capture => panic!("capture completed before live-handle acquisition"),
            acquired = acquire_before_release(&f, descendant) => acquired,
        };
        (capture.await, acquired)
    };
    let probes = acquired.expect("acquire fixture-owned live handles before proceed");
    let observations = sample_handles(&probes).await;
    // These are outer fixture observations, not the helper's owned_cleanup flag.
    println!(
        "{}",
        json!({
            "schema_version": 1, "observation": "publication_capture_fixture_cleanup",
            "source": "held_windows_process_handles", "mode": mode, "stderr": stderr,
            "wait_budget_ms": 2000, "processes": observations,
        })
    );
    assert!(
        observations.iter().all(|value| value["exited"] == true),
        "fixture process cleanup not observed: {observations:?}"
    );
    assert!(
        started.elapsed() < Duration::from_secs(12),
        "capture/observation exceeded bound"
    );
    let receipt = captured.unwrap();
    assert_eq!(receipt.process_id, Some(probes[0].pid));
    assert!(
        receipt.cleanup_error.is_none(),
        "{:?}",
        receipt.cleanup_error
    );
    f.assert_retained(&receipt);
    receipt
}

#[tokio::test]
async fn publication_capture_live_handles_observe_ordinary_success() {
    let receipt = run_observed("success", false).await;
    assert_eq!(receipt.termination, Termination::Exited);
    assert!(receipt.status.unwrap().success());
    assert!(receipt.stdout.complete && receipt.stderr.complete);
}

#[tokio::test]
async fn publication_capture_live_handles_observe_devnull_descendant_after_root_exit() {
    let receipt = run_observed("devnull", false).await;
    assert_eq!(receipt.termination, Termination::Exited);
    assert!(receipt.status.unwrap().success());
    assert!(receipt.stdout.complete && receipt.stderr.complete);
    assert!(String::from_utf8_lossy(&receipt.stdout.prefix).contains("root-exited"));
}

#[tokio::test]
async fn publication_capture_live_handles_observe_inherited_pipe_timeout() {
    let receipt = run_observed("inherited", false).await;
    assert_eq!(receipt.termination, Termination::TimedOut);
    assert!(receipt.status.unwrap().success());
    assert!(String::from_utf8_lossy(&receipt.stdout.prefix).contains("root-exited"));
}

#[tokio::test]
async fn publication_capture_live_handles_observe_direct_timeout() {
    let receipt = run_observed("timeout", false).await;
    assert_eq!(receipt.termination, Termination::TimedOut);
    assert!(String::from_utf8_lossy(&receipt.stdout.prefix).contains("before-timeout"));
    assert!(String::from_utf8_lossy(&receipt.stderr.prefix).contains("timeout-error"));
}

#[tokio::test]
async fn publication_capture_live_handles_observe_each_pipe_overflow() {
    for stderr in [false, true] {
        let receipt = run_observed("overflow", stderr).await;
        assert_eq!(receipt.termination, Termination::OutputLimit);
        assert!(receipt.stdout.prefix.len() <= STDOUT_LIMIT);
        assert!(receipt.stderr.prefix.len() <= STDERR_LIMIT);
        let stream = if stderr {
            &receipt.stderr
        } else {
            &receipt.stdout
        };
        assert_eq!(
            stream.prefix.len(),
            if stderr { STDERR_LIMIT } else { STDOUT_LIMIT }
        );
        assert!(!stream.complete);
    }
}
