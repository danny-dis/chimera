use std::process::Command;

const SPEC: &str = "# Spec: Write a result\n\n## Goal\nCreate result.txt containing hello.\n\n## Acceptance Criteria\n- [ ] result.txt exists\n\n## Out of Scope\n- Publishing\n";

fn write_checks(spec: &std::path::Path) {
    let plan = serde_json::json!({
        "schema_version": 1,
        "policy_id": "trusted-local-cli-fixture-v1",
        "checks": [{
            "criterion_id": "criterion-1",
            "criterion_text": "result.txt exists",
            "evaluator_id": "local-file-exists-v1",
            "command": "[ -f result.txt ]"
        }]
    });
    std::fs::write(
        format!("{}.checks.json", spec.display()),
        serde_json::to_vec(&plan).unwrap(),
    )
    .unwrap();
}

#[test]
fn default_noop_cannot_claim_verified_success() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    let spec = dir.path().join("spec.md");
    std::fs::write(&spec, SPEC).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["run", "--spec"])
        .arg(&spec)
        .arg("--repo")
        .arg(&repo)
        .args(["--test-cmd", "exit 7"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "noop falsely succeeded: {stderr}");
    assert!(!stderr.contains("Verdict: pass"));
    assert!(
        !repo.join(".ghost").exists(),
        "rejected runtime created durable run state"
    );
}

fn init_repo(repo: &std::path::Path) {
    for args in [
        vec!["init"],
        vec!["config", "user.name", "Fixture"],
        vec!["config", "user.email", "fixture@example.invalid"],
        vec!["config", "commit.gpgsign", "false"],
    ] {
        assert!(Command::new("git")
            .args(args)
            .current_dir(repo)
            .output()
            .unwrap()
            .status
            .success());
    }
    std::fs::write(repo.join("README.md"), "fixture\n").unwrap();
    assert!(Command::new("git")
        .args(["add", "README.md"])
        .current_dir(repo)
        .output()
        .unwrap()
        .status
        .success());
    assert!(Command::new("git")
        .args(["commit", "-m", "fixture"])
        .current_dir(repo)
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn configured_custom_worker_runs_real_verification_and_preserves_candidate() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    init_repo(&repo);
    let spec = dir.path().join("spec.md");
    std::fs::write(&spec, SPEC).unwrap();
    write_checks(&spec);
    let script = dir.path().join("worker fixture.py");
    std::fs::write(&script, "import json,sys,pathlib\nr=json.load(sys.stdin)\npathlib.Path(r['workspace'], 'result.txt').write_text('hello\\n')\nprint(json.dumps({'type':'final','message':'fixture only'}))\n").unwrap();
    let python = if cfg!(windows) { "python" } else { "python3" };
    let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["run", "--spec"])
        .arg(&spec)
        .arg("--repo")
        .arg(&repo)
        .args([
            "--runtime",
            "custom:fixture",
            "--worker-program",
            python,
            "--worker-arg",
        ])
        .arg(&script)
        .args([
            "--allow-trusted-local",
            "--test-cmd",
            "grep -qx hello result.txt && printf 'actual verification passed'",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !repo.join("result.txt").exists(),
        "primary checkout was modified"
    );
    let log = std::fs::read_dir(repo.join(".ghost/runs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
        .unwrap();
    let events: Vec<serde_json::Value> = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let path = events
        .iter()
        .find(|v| v["kind"] == "worktree_created")
        .unwrap()["path"]
        .as_str()
        .unwrap();
    assert!(std::path::Path::new(path).join("result.txt").exists());
    assert!(events.iter().any(|v| v["kind"] == "tests_finished"
        && v["output_tail"]
            .as_str()
            .unwrap()
            .contains("actual verification passed")));
    assert_eq!(events.last().unwrap()["verdict"], "pass");
    let evidence = std::fs::read_to_string(log.with_extension("evidence.md")).unwrap();
    assert!(evidence.contains("not independently assessed"));
    assert!(Command::new("git")
        .args(["worktree", "remove", "--force", path])
        .current_dir(&repo)
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn execution_requires_explicit_trust_and_a_nonblank_test_command() {
    let dir = tempfile::tempdir().unwrap();
    let spec = dir.path().join("spec.md");
    std::fs::write(&spec, SPEC).unwrap();
    for extra in [vec![], vec!["--allow-trusted-local", "--test-cmd", "  "]] {
        let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
            .args(["run", "--spec"])
            .arg(&spec)
            .arg("--repo")
            .arg(dir.path())
            .args(["--runtime", "custom:fixture", "--worker-program", "python"])
            .args(extra)
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(!dir.path().join(".ghost").exists());
    }
}

#[test]
fn missing_criterion_plan_cannot_run_an_optimistic_worker() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    init_repo(&repo);
    let spec = dir.path().join("spec.md");
    std::fs::write(&spec, SPEC).unwrap();
    let marker = dir.path().join("worker-started");
    let script = dir.path().join("worker.py");
    std::fs::write(&script, format!(
        "import json,sys,pathlib\nr=json.load(sys.stdin)\npathlib.Path({:?}).write_text('started')\npathlib.Path(r['workspace'],'result.txt').write_text('hello')\nprint(json.dumps({{'type':'final','message':'done'}}))\n",
        marker.to_string_lossy()
    )).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["run", "--spec"])
        .arg(&spec)
        .arg("--repo")
        .arg(&repo)
        .args(["--runtime", "custom:fixture", "--worker-program"])
        .arg(if cfg!(windows) { "python" } else { "python3" })
        .arg("--worker-arg")
        .arg(&script)
        .args(["--allow-trusted-local", "--test-cmd", "true"])
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "missing evidence plan claimed success"
    );
    assert!(!marker.exists(), "worker ran without a complete check plan");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("Verdict: pass"));
    let runs = repo.join(".ghost/runs");
    if runs.exists() {
        for entry in std::fs::read_dir(runs).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|s| s.to_str()) != Some("jsonl") {
                continue;
            }
            let events: Vec<serde_json::Value> = std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
            let last = events.last().expect("run record must not be empty");
            assert_eq!(
                last["kind"], "run_finished",
                "missing plan left an orphan run"
            );
            assert_ne!(last["verdict"], "pass");
        }
    }
}

#[test]
fn unsupported_native_adapter_is_not_replaced_with_noop() {
    let dir = tempfile::tempdir().unwrap();
    let spec = dir.path().join("spec.md");
    std::fs::write(&spec, SPEC).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["run", "--spec"])
        .arg(&spec)
        .arg("--repo")
        .arg(dir.path())
        .args(["--runtime", "codex", "--test-cmd", "true"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(!dir.path().join(".ghost").exists());
}

#[test]
fn dry_run_has_no_state_side_effects() {
    let dir = tempfile::tempdir().unwrap();
    let spec = dir.path().join("spec.md");
    std::fs::write(&spec, SPEC).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["run", "--spec"])
        .arg(spec)
        .arg("--repo")
        .arg(dir.path())
        .arg("--dry-run")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Criteria count: 1"));
    assert!(!dir.path().join(".ghost").exists());
}

#[test]
fn cli_failure_paths_return_nonzero_and_persist_real_evidence() {
    for (exit_code, sleep, test_cmd, expected) in [
        (
            0,
            0,
            "printf 'real failing verification'; exit 9",
            "escalated",
        ),
        (7, 0, "true", "escalated"),
        (0, 5, "true", "fail"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        init_repo(&repo);
        let spec = dir.path().join("spec.md");
        std::fs::write(&spec, SPEC).unwrap();
        write_checks(&spec);
        let script = dir.path().join("worker.py");
        std::fs::write(&script, format!("import json,sys,pathlib,time\nr=json.load(sys.stdin)\npathlib.Path(r['workspace'], 'result.txt').write_text('hello\\n')\ntime.sleep({sleep})\nsys.exit({exit_code})\n")).unwrap();
        let python = if cfg!(windows) { "python" } else { "python3" };
        let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
            .args(["run", "--spec"])
            .arg(&spec)
            .arg("--repo")
            .arg(&repo)
            .args([
                "--runtime",
                "custom:fixture",
                "--worker-program",
                python,
                "--worker-arg",
            ])
            .arg(&script)
            .args([
                "--allow-trusted-local",
                "--test-cmd",
                test_cmd,
                "--worker-timeout-secs",
                if sleep == 0 { "30" } else { "1" },
            ])
            .output()
            .unwrap();
        assert!(!out.status.success(), "failure path claimed success");
        let log = std::fs::read_dir(repo.join(".ghost/runs"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
            .unwrap();
        let events: Vec<serde_json::Value> = std::fs::read_to_string(&log)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(events.last().unwrap()["verdict"], expected);
        let evidence = std::fs::read_to_string(log.with_extension("evidence.md")).unwrap();
        if exit_code == 0 && sleep == 0 {
            assert!(evidence.contains("real failing verification"));
        }
        if sleep > 0 {
            assert!(evidence.contains("timed out"));
        }
        let path = events
            .iter()
            .find(|v| v["kind"] == "worktree_created")
            .unwrap()["path"]
            .as_str()
            .unwrap();
        assert!(std::path::Path::new(path).exists());
        assert!(Command::new("git")
            .args(["worktree", "remove", "--force", path])
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success());
    }
}
