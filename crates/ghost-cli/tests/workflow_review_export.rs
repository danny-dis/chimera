use std::process::Command;

#[test]
fn review_is_a_local_read_only_command_without_worker_configuration() {
    let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workflow", "review", "--help"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "missing review command: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let help = String::from_utf8_lossy(&out.stdout);
    for flag in ["--plan", "--repo", "--state-dir"] {
        assert!(help.contains(flag), "missing {flag}");
    }
    assert!(!help.contains("--worker-program"));
    assert!(!help.contains("--allow-trusted-local"));
}

#[test]
fn failed_review_prints_no_success_packet_or_execution_request() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workflow", "review", "--plan"])
        .arg(dir.path().join("missing-plan.json"))
        .arg("--repo")
        .arg(dir.path())
        .arg("--state-dir")
        .arg(dir.path().join("missing-state"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(!dir.path().join("missing-state").exists());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("worker-program"));
}
