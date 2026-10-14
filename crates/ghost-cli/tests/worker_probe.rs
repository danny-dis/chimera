use std::process::Command;

fn python() -> std::path::PathBuf {
    let output = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args(["-c", "import sys; print(sys.executable)"])
        .output()
        .unwrap();
    assert!(output.status.success());
    std::path::PathBuf::from(String::from_utf8(output.stdout).unwrap().trim())
}

#[test]
fn explicit_probe_requires_a_real_artifact_and_never_claims_readiness() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("worker.py");
    std::fs::write(
        &script,
        r#"import json, pathlib, sys
req = json.load(sys.stdin)
root = pathlib.Path(req['workspace'])
(root / 'ghost-probe-output.txt').write_bytes((root / 'ghost-probe-input.txt').read_bytes())
print(json.dumps({'type':'tool_call','tool':'file','summary':'read input and write output'}))
print(json.dumps({'type':'final','message':'fixture complete'}))
"#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args([
            "--server",
            "not-a-url",
            "workers",
            "probe",
            "--allow-execution",
            "--worker-program",
        ])
        .arg(python())
        .arg("--worker-arg")
        .arg(&script)
        .arg("--probe-root")
        .arg(dir.path())
        .args(["--deadline-secs", "10"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["conformance_passed"], true);
    assert_eq!(report["readiness"], "unqualified");
    assert_eq!(report["scope"], "trusted_local_custom_protocol");
    assert!(std::path::Path::new(report["workspace"].as_str().unwrap())
        .join("ghost-probe-output.txt")
        .is_file());
}

fn fixture_probe(script_body: &str) -> (tempfile::TempDir, std::process::Output) {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("worker.py");
    std::fs::write(&script, format!("import json, pathlib, sys, time\nreq=json.load(sys.stdin)\nroot=pathlib.Path(req['workspace'])\n{script_body}\n")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "probe", "--allow-execution", "--worker-program"])
        .arg(python())
        .arg("--worker-arg")
        .arg(&script)
        .arg("--probe-root")
        .arg(dir.path())
        .args(["--deadline-secs", "10"])
        .output()
        .unwrap();
    (dir, output)
}

#[test]
fn failures_never_become_conformance_success() {
    let copy = "(root/'ghost-probe-output.txt').write_bytes((root/'ghost-probe-input.txt').read_bytes())\n";
    let events = "print(json.dumps({'type':'tool_call','tool':'file','summary':'copy'}))\nprint(json.dumps({'type':'final','message':'done'}))\n";
    for (name, body, expected) in [
        ("empty-success", String::new(), "artifact_mismatch"),
        (
            "greeting-only",
            "print('hello')".into(),
            "artifact_mismatch",
        ),
        (
            "wrong-workspace",
            format!("(root.parent/'ghost-probe-output.txt').write_text('wrong')\n{events}"),
            "artifact_mismatch",
        ),
        (
            "incorrect-artifact",
            format!("(root/'ghost-probe-output.txt').write_text('wrong')\n{events}"),
            "artifact_mismatch",
        ),
        (
            "input-changed",
            format!("{copy}(root/'ghost-probe-input.txt').write_text('changed')\n{events}"),
            "input_changed",
        ),
        (
            "no-tool",
            format!("{copy}print('{{\"type\":\"final\",\"message\":\"done\"}}')"),
            "tool_evidence_missing",
        ),
        (
            "no-final",
            format!(
                "{copy}print('{{\"type\":\"tool_call\",\"tool\":\"file\",\"summary\":\"copy\"}}')"
            ),
            "final_missing",
        ),
        (
            "malformed-json",
            format!("{copy}print('not JSON')"),
            "protocol_invalid",
        ),
        (
            "nonzero-exit",
            format!("{copy}{events}sys.exit(3)"),
            "process_nonzero",
        ),
        (
            "stdout-flood",
            "sys.stdout.write('x'*65537)".into(),
            "execution_failed",
        ),
        (
            "stderr-flood",
            "sys.stderr.write('x'*65537)".into(),
            "execution_failed",
        ),
        (
            "oversized-artifact",
            format!("(root/'ghost-probe-output.txt').write_bytes(b'x'*257)\n{events}"),
            "artifact_mismatch",
        ),
        (
            "directory-artifact",
            format!("(root/'ghost-probe-output.txt').mkdir()\n{events}"),
            "artifact_mismatch",
        ),
    ] {
        let (_dir, output) = fixture_probe(&body);
        assert!(!output.status.success(), "{name} unexpectedly passed");
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["conformance_passed"], false, "{name}");
        assert_eq!(report["readiness"], "unqualified", "{name}");
        assert_eq!(report["failure"], expected, "{name}");
    }
}

#[test]
fn extension_events_preserve_a_valid_custom_protocol() {
    let (_dir, output) = fixture_probe("(root/'ghost-probe-output.txt').write_bytes((root/'ghost-probe-input.txt').read_bytes())\nprint('{\"type\":\"future_extension\",\"data\":1}')\nprint('{\"type\":\"tool_call\",\"tool\":\"file\",\"summary\":\"copy\"}')\nprint('{\"type\":\"finished\",\"exit_code\":0}')\nprint('{\"type\":\"final\",\"message\":\"done\"}')");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_consent_and_relative_paths_have_no_filesystem_side_effects() {
    let dir = tempfile::tempdir().unwrap();
    for (consent, program, root) in [
        (false, python(), dir.path().to_path_buf()),
        (
            true,
            std::path::PathBuf::from("python"),
            dir.path().to_path_buf(),
        ),
        (true, python(), std::path::PathBuf::from(".")),
    ] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ghost-cli"));
        command
            .args(["workers", "probe", "--worker-program"])
            .arg(program)
            .arg("--probe-root")
            .arg(root);
        if consent {
            command.arg("--allow-execution");
        }
        let output = command.output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none());
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(
            message.contains(if consent {
                "absolute local"
            } else {
                "requires explicit"
            }),
            "{message}"
        );
    }
}

#[test]
fn hanging_worker_is_rejected_by_the_process_deadline() {
    let started = std::time::Instant::now();
    let (_dir, output) = fixture_probe("time.sleep(60)");
    assert!(!output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["conformance_passed"], false);
    assert_eq!(report["readiness"], "unqualified");
    assert_eq!(report["failure"], "deadline_exceeded");
    assert!(started.elapsed() < std::time::Duration::from_secs(40));
}

#[test]
fn missing_event_log_is_reported_as_failed_evidence() {
    let (_dir, output) = fixture_probe("import tempfile\nchallenge=(root/'ghost-probe-input.txt').read_text().strip().removeprefix('ghost-probe-')\njob=root.name.removeprefix('ghost-probe-')\nlog=pathlib.Path(tempfile.gettempdir())/('ghost-'+job+'-'+challenge+'.ndjson')\nassert log.is_file()\nlog.unlink()\n(root/'ghost-probe-output.txt').write_bytes((root/'ghost-probe-input.txt').read_bytes())\nprint('{\"type\":\"tool_call\",\"tool\":\"file\",\"summary\":\"copy\"}')\nprint('{\"type\":\"final\",\"message\":\"done\"}')");
    assert!(!output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["conformance_passed"], false);
    assert_eq!(report["failure"], "event_evidence_invalid");
}

#[cfg(unix)]
#[test]
fn symbolic_link_artifact_is_rejected() {
    let (_dir, output) = fixture_probe("(root/'ghost-probe-output.txt').symlink_to(root/'ghost-probe-input.txt')\nassert (root/'ghost-probe-output.txt').is_symlink()\nprint('{\"type\":\"tool_call\",\"tool\":\"file\",\"summary\":\"link\"}')\nprint('{\"type\":\"final\",\"message\":\"done\"}')");
    assert!(!output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["failure"], "artifact_mismatch");
}

#[cfg(windows)]
#[test]
fn junction_reparse_point_artifact_is_rejected() {
    let (_dir, output) = fixture_probe(
        r#"import ctypes, os, subprocess
normal=pathlib.Path(str(root).removeprefix('\\\\?\\'))
target=normal/'junction-target'; target.mkdir()
artifact=normal/'ghost-probe-output.txt'
result=subprocess.run([os.environ['COMSPEC'],'/d','/c','mklink','/J',str(artifact),str(target)],capture_output=True)
assert result.returncode==0, result.stderr
ctypes.windll.kernel32.GetFileAttributesW.argtypes=[ctypes.c_wchar_p]
assert ctypes.windll.kernel32.GetFileAttributesW(str(artifact)) & 0x400
print('{"type":"tool_call","tool":"file","summary":"junction"}')
print('{"type":"final","message":"done"}')
"#,
    );
    assert!(!output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["failure"], "artifact_mismatch");
}

#[test]
fn blank_protocol_records_are_not_silently_discarded() {
    let copy = "(root/'ghost-probe-output.txt').write_bytes((root/'ghost-probe-input.txt').read_bytes())\n";
    let events = "print('{\"type\":\"tool_call\",\"tool\":\"file\",\"summary\":\"copy\"}')\nprint('{\"type\":\"final\",\"message\":\"done\"}')\n";
    for body in [
        format!("{copy}print()\n{events}"),
        format!("{copy}{events}print()"),
    ] {
        let (_dir, output) = fixture_probe(&body);
        assert!(!output.status.success(), "blank protocol record accepted");
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["failure"], "protocol_invalid");
    }
}

#[test]
fn rejected_requests_do_not_launch_a_marker_producing_worker() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("probes");
    std::fs::create_dir(&root).unwrap();
    let script = dir.path().join("marker.py");
    let marker = dir.path().join("must-not-exist");
    std::fs::write(
        &script,
        "import pathlib,sys\npathlib.Path(sys.argv[1]).write_text('launched')\n",
    )
    .unwrap();
    for (consent, program, probe_root) in [
        (false, python(), root.clone()),
        (
            true,
            std::path::PathBuf::from(if cfg!(windows) {
                "python.exe"
            } else {
                "python3"
            }),
            root.clone(),
        ),
        (true, python(), std::path::PathBuf::from(".")),
    ] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ghost-cli"));
        command
            .args(["workers", "probe", "--worker-program"])
            .arg(program)
            .arg("--worker-arg")
            .arg(&script)
            .arg("--worker-arg")
            .arg(&marker)
            .arg("--probe-root")
            .arg(probe_root);
        if consent {
            command.arg("--allow-execution");
        }
        let output = command.output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!marker.exists(), "rejected request launched worker");
        assert!(std::fs::read_dir(&root).unwrap().next().is_none());
    }
}

#[test]
fn invalid_known_events_and_post_final_records_are_rejected() {
    let copy = "(root/'ghost-probe-output.txt').write_bytes((root/'ghost-probe-input.txt').read_bytes())\n";
    let good_tool = "print(json.dumps({'type':'tool_call','tool':'file','summary':'copy'}))\n";
    let final_event = "print(json.dumps({'type':'final','message':'done'}))\n";
    for (name, events) in [
        ("invalid-tool", format!("print('{{\"type\":\"tool_call\"}}')\n{final_event}")),
        ("empty-tool", format!("print('{{\"type\":\"tool_call\",\"tool\":\"\",\"summary\":\"\"}}')\n{final_event}")),
        ("error-event", format!("{good_tool}print('{{\"type\":\"error\",\"message\":\"quota\",\"recoverable\":true}}')\n{final_event}")),
        ("failed-finished", format!("{good_tool}print('{{\"type\":\"finished\",\"exit_code\":3}}')\n{final_event}")),
        ("after-final", format!("{good_tool}{final_event}print('{{\"type\":\"message\",\"text\":\"late\"}}')")),
        ("duplicate-final", format!("{good_tool}{final_event}{final_event}")),
    ] {
        let (_dir, output) = fixture_probe(&format!("{copy}{events}"));
        assert!(!output.status.success(), "{name} accepted: {}", String::from_utf8_lossy(&output.stdout));
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["conformance_passed"], false, "{name}");
        assert_eq!(report["failure"], "protocol_invalid", "{name}");
    }
}
