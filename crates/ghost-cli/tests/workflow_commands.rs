use std::process::Command;

#[test]
fn workflow_is_an_explicit_local_command_with_checkpoint_and_reconciliation_controls() {
    let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workflow", "--help"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let help = String::from_utf8_lossy(&out.stdout);
    assert!(help.contains("run") && help.contains("abort") && help.contains("status"));
    let run = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workflow", "run", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8_lossy(&run.stdout);
    assert!(help.contains("--step") && help.contains("--allow-trusted-local"));
}

#[test]
fn workflow_execution_without_consent_starts_no_worker() {
    let out = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args([
            "workflow",
            "run",
            "--plan",
            "missing",
            "--repo",
            ".",
            "--state-dir",
            "missing",
            "--worker-program",
            "missing",
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("allow-trusted-local"));
}
