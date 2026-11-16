use super::*;
use crate::workflow::InputPin;
use ghost_process::Termination;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf, time::Instant};
use tempfile::TempDir;

const PYTHON: &str =
    "C:/Users/pc/AppData/Roaming/uv/python/cpython-3.11.15-windows-x86_64-none/python.exe";
const SCRIPT: &str = r#"
import json, os, subprocess, sys, time
from pathlib import Path
args = sys.argv[1:]
request = Path(args[args.index('--request') + 1])
mode = json.loads(request.read_text())['mode']
if mode == 'timeout':
    print('before-timeout', flush=True)
    print('timeout-error', file=sys.stderr, flush=True)
    time.sleep(30)
elif mode == 'descendant':
    subprocess.Popen([sys.executable, '-I', '-B', '-c',
                      'import time; print("descendant", flush=True); time.sleep(30)'])
    print('root-exited', flush=True)
elif mode == 'overflow':
    stream = sys.stderr if json.loads(request.read_text())['stderr'] else sys.stdout
    stream.buffer.write(b'x' * (2 * 1024 * 1024))
    stream.flush()
elif mode == 'nonzero':
    print('partial-output', flush=True)
    print('failure-detail', file=sys.stderr, flush=True)
    sys.exit(17)
elif mode == 'mutate':
    Path(__file__).write_text('# changed pinned script\n')
    print('changed', flush=True)
else:
    print(json.dumps({'args': args, 'cwd': os.getcwd(),
                      'env_keys': sorted(os.environ),
                      'temp': [os.environ[k] for k in ('TEMP', 'TMP', 'TMPDIR')],
                      'no_bytecode': os.environ['PYTHONDONTWRITEBYTECODE'],
                      'no_prompt': os.environ['GH_PROMPT_DISABLED'],
                      'isolated': sys.flags.isolated,
                      'dont_write_bytecode': sys.dont_write_bytecode}))
"#;

struct Fixture {
    _root: TempDir,
    policy: PublicationPolicy,
    request: PathBuf,
    attempt: PathBuf,
    fingerprint: String,
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

impl Fixture {
    fn new(mode: &str) -> Self {
        let scratch =
            PathBuf::from("C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch");
        let root = tempfile::Builder::new()
            .prefix("pc-")
            .tempdir_in(scratch)
            .unwrap();
        let script = root.path().join("helper.py");
        fs::write(&script, SCRIPT).unwrap();
        let request = root.path().join("request.json");
        let bytes = serde_json::to_vec(&json!({"mode": mode, "stderr": false})).unwrap();
        fs::write(&request, &bytes).unwrap();
        let attempt = root.path().join("attempt");
        fs::create_dir(&attempt).unwrap();
        let mut policy = PublicationPolicy {
            program: InputPin {
                path: PathBuf::from(PYTHON),
                sha256: digest(&fs::read(PYTHON).expect("pinned fixture Python must exist")),
            },
            script: InputPin {
                path: script,
                sha256: digest(SCRIPT.as_bytes()),
            },
            args: vec![],
            inputs: vec![],
            target: "zoey-bots/capture-fixture".into(),
            ref_name: "refs/heads/main".into(),
            timeout_secs: 5,
        };
        policy.freeze(root.path()).unwrap();
        Self {
            _root: root,
            policy,
            request,
            attempt,
            fingerprint: digest(&bytes),
        }
    }

    async fn publish(&self) -> Result<CaptureReceipt> {
        invoke(
            &self.policy,
            &self.request,
            &self.fingerprint,
            &self.attempt,
            None,
        )
        .await
    }

    fn assert_retained(&self, receipt: &CaptureReceipt) {
        assert!(receipt.sink_error.is_none(), "{:?}", receipt.sink_error);
        assert_eq!(
            fs::read(self.attempt.join("helper.stdout")).unwrap(),
            receipt.stdout.prefix
        );
        assert_eq!(
            fs::read(self.attempt.join("helper.stderr")).unwrap(),
            receipt.stderr.prefix
        );
        let mut names: Vec<_> = fs::read_dir(&self.attempt)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        assert_eq!(
            names,
            vec!["helper.capture.json", "helper.stderr", "helper.stdout"]
        );
        let facts: Value =
            serde_json::from_slice(&fs::read(self.attempt.join("helper.capture.json")).unwrap())
                .unwrap();
        assert_eq!(
            facts,
            json!({
                "schema_version": 1,
                "termination": format!("{:?}", receipt.termination),
                "exit_code": receipt.status.and_then(|status| status.code()),
                "exit_success": receipt.status.is_some_and(|status| status.success()),
                "process_id": receipt.process_id,
                "stdout_complete": receipt.stdout.complete,
                "stderr_complete": receipt.stderr.complete,
                "stdout_bytes": receipt.stdout.total_bytes,
                "stderr_bytes": receipt.stderr.total_bytes,
                "error": receipt.error.as_ref().map(ToString::to_string),
                "sink_error": receipt.sink_error.as_ref().map(ToString::to_string),
                "cleanup_error": receipt.cleanup_error.as_ref().map(ToString::to_string),
            })
        );
    }
}

#[tokio::test]
async fn publication_capture_success_has_literal_cli_and_scrubbed_environment() {
    let f = Fixture::new("success");
    let receipt = f.publish().await.unwrap();
    assert_eq!(receipt.termination, Termination::Exited);
    assert!(receipt.status.unwrap().success());
    assert!(receipt.stdout.complete && receipt.stderr.complete);
    assert!(receipt.error.is_none() && receipt.cleanup_error.is_none());
    f.assert_retained(&receipt);
    let value: Value = serde_json::from_slice(&receipt.stdout.prefix).unwrap();
    assert_eq!(
        value["args"],
        json!([
            "--operation",
            "publish",
            "--request",
            f.request,
            "--request-sha256",
            f.fingerprint
        ])
    );
    let cwd = PathBuf::from(value["cwd"].as_str().unwrap())
        .canonicalize()
        .unwrap();
    assert_eq!(
        cwd,
        f.policy
            .script
            .path
            .parent()
            .unwrap()
            .canonicalize()
            .unwrap()
    );
    assert_eq!(value["temp"], json!([f.attempt, f.attempt, f.attempt]));
    assert_eq!(value["isolated"], 1);
    assert_eq!(value["dont_write_bytecode"], true);
    assert_eq!(value["no_bytecode"], "1");
    assert_eq!(value["no_prompt"], "1");
    for key in value["env_keys"].as_array().unwrap() {
        let key = key.as_str().unwrap().to_ascii_uppercase();
        assert!(
            ALLOWED_ENV.contains(&key.as_str())
                || [
                    "TEMP",
                    "TMP",
                    "TMPDIR",
                    "PYTHONDONTWRITEBYTECODE",
                    "GH_PROMPT_DISABLED"
                ]
                .contains(&key.as_str()),
            "unexpected inherited key: {key}"
        );
    }
    assert!(!f
        .policy
        .script
        .path
        .parent()
        .unwrap()
        .join("__pycache__")
        .exists());
}

#[tokio::test]
async fn publication_capture_nonzero_retains_both_streams() {
    let f = Fixture::new("nonzero");
    let receipt = f.publish().await.unwrap();
    assert_eq!(receipt.termination, Termination::Exited);
    assert_eq!(receipt.status.unwrap().code(), Some(17));
    assert!(receipt.stdout.complete && receipt.stderr.complete);
    assert!(String::from_utf8_lossy(&receipt.stdout.prefix).contains("partial-output"));
    assert!(String::from_utf8_lossy(&receipt.stderr.prefix).contains("failure-detail"));
    f.assert_retained(&receipt);
}

#[tokio::test]
async fn publication_capture_timeout_retains_partial_evidence() {
    let mut f = Fixture::new("timeout");
    f.policy.timeout_secs = 1;
    let started = Instant::now();
    let receipt = f.publish().await.unwrap();
    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!(receipt.termination, Termination::TimedOut);
    assert!(String::from_utf8_lossy(&receipt.stdout.prefix).contains("before-timeout"));
    assert!(String::from_utf8_lossy(&receipt.stderr.prefix).contains("timeout-error"));
    f.assert_retained(&receipt);
}

#[tokio::test]
async fn publication_capture_each_pipe_has_its_own_limit() {
    for stderr in [false, true] {
        let mut f = Fixture::new("overflow");
        let bytes = serde_json::to_vec(&json!({"mode": "overflow", "stderr": stderr})).unwrap();
        fs::write(&f.request, &bytes).unwrap();
        f.fingerprint = digest(&bytes);
        let receipt = f.publish().await.unwrap();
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
        f.assert_retained(&receipt);
    }
}

#[tokio::test]
async fn publication_capture_root_exit_with_inherited_pipes_still_has_deadline() {
    let mut f = Fixture::new("descendant");
    f.policy.timeout_secs = 1;
    let started = Instant::now();
    let receipt = f.publish().await.unwrap();
    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!(receipt.termination, Termination::TimedOut);
    assert!(receipt.status.unwrap().success());
    assert!(String::from_utf8_lossy(&receipt.stdout.prefix).contains("root-exited"));
    f.assert_retained(&receipt);
}

#[tokio::test]
async fn publication_capture_verify_does_not_touch_previous_evidence() {
    let f = Fixture::new("success");
    let receipt = f.publish().await.unwrap();
    f.assert_retained(&receipt);
    let evidence = ["helper.capture.json", "helper.stdout", "helper.stderr"];
    let before: Vec<_> = evidence
        .iter()
        .map(|name| fs::read(f.attempt.join(name)).unwrap())
        .collect();
    let qualification = FilePin {
        path: f.request.clone(),
        sha256: f.fingerprint.clone(),
        byte_len: fs::metadata(&f.request).unwrap().len(),
    };
    let verified = invoke(
        &f.policy,
        &f.request,
        &f.fingerprint,
        &f.attempt,
        Some(&qualification),
    )
    .await
    .unwrap();
    assert_eq!(verified.termination, Termination::Exited);
    assert!(verified.status.unwrap().success());
    assert!(verified.stdout.complete && verified.stderr.complete);
    assert!(verified.error.is_none() && verified.sink_error.is_none());
    let value: Value = serde_json::from_slice(&verified.stdout.prefix).unwrap();
    assert_eq!(
        value["args"],
        json!([
            "--operation",
            "verify",
            "--request",
            f.request,
            "--request-sha256",
            f.fingerprint,
            "--qualification-pin",
            serde_json::to_string(&qualification).unwrap()
        ])
    );
    f.assert_retained(&receipt);
    let after: Vec<_> = evidence
        .iter()
        .map(|name| fs::read(f.attempt.join(name)).unwrap())
        .collect();
    assert_eq!(after, before, "verify must preserve every evidence byte");
    let absent = f.attempt.join("absent");
    let verified = invoke(
        &f.policy,
        &f.request,
        &f.fingerprint,
        &absent,
        Some(&qualification),
    )
    .await
    .unwrap();
    assert!(verified.status.unwrap().success());
    assert!(!absent.exists());
}

#[tokio::test]
async fn publication_capture_rejects_args_bad_sha_and_changed_input_before_output() {
    let mut f = Fixture::new("success");
    f.policy.args.push("--untrusted".into());
    assert!(f.publish().await.is_err());
    f.policy.args.clear();
    for fingerprint in ["", "abc", &"A".repeat(64), &"g".repeat(64), &"0".repeat(63)] {
        assert!(invoke(&f.policy, &f.request, fingerprint, &f.attempt, None)
            .await
            .is_err());
    }
    fs::write(&f.policy.script.path, "# altered\n").unwrap();
    assert!(f.publish().await.is_err());
    assert_eq!(fs::read_dir(&f.attempt).unwrap().count(), 0);
}

#[tokio::test]
async fn publication_capture_rechecks_policy_after_process_exit() {
    let f = Fixture::new("mutate");
    assert!(f.publish().await.is_err());
    assert!(
        String::from_utf8_lossy(&fs::read(f.attempt.join("helper.stdout")).unwrap())
            .contains("changed")
    );
    assert!(f.attempt.join("helper.stderr").is_file());
    let bytes = fs::read(f.attempt.join("helper.capture.json"))
        .expect("capture facts lost after postflight pin drift");
    let facts: Value = serde_json::from_slice(&bytes).unwrap();
    let pid = facts["process_id"].as_u64().expect("captured helper PID");
    assert!(pid > 0);
    assert_eq!(
        facts,
        json!({
            "schema_version": 1, "termination": "Exited",
            "exit_code": 0, "exit_success": true, "process_id": pid,
            "stdout_complete": true, "stderr_complete": true,
            "stdout_bytes": fs::metadata(f.attempt.join("helper.stdout")).unwrap().len(),
            "stderr_bytes": 0,
            "error": null, "sink_error": null, "cleanup_error": null,
        })
    );
}

#[tokio::test]
async fn publication_capture_refuses_existing_stream_files_without_overwrite() {
    for name in ["helper.stdout", "helper.stderr"] {
        let f = Fixture::new("success");
        fs::write(f.attempt.join(name), b"original").unwrap();
        assert!(f.publish().await.is_err());
        assert_eq!(fs::read(f.attempt.join(name)).unwrap(), b"original");
    }
}

#[path = "publication_capture_probe_tests.rs"]
mod cleanup_probes;
