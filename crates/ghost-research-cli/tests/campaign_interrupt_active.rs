#![cfg(windows)]

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn active_ctrl_c_is_owned_by_controller_and_preserves_durable_cancellation() {
    active_console_broadcast("ranker-ctrlc", "worker_not_killed_by_console_ctrlc");
}

#[test]
fn active_ctrl_break_broadcast_is_owned_by_controller_and_preserves_durable_cancellation() {
    active_console_broadcast(
        "ranker-break-broadcast",
        "worker_not_killed_by_console_break",
    );
}

fn active_console_broadcast(case: &str, isolation_check: &str) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let fixture = tempfile::tempdir().unwrap();
    let interpreter = fixture.path().join("interrupt-python.exe");
    let built = Command::new("rustc")
        .current_dir(&root)
        .args([
            "--edition",
            "2021",
            "-O",
            "-C",
            "debuginfo=0",
            "-C",
            "strip=symbols",
        ])
        .arg("crates/ghost-research-cli/tests/fixtures/interrupt_python.rs")
        .arg("-o")
        .arg(&interpreter)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "fixture compilation: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    assert!(
        std::fs::metadata(&interpreter).unwrap().len() <= ghost_research::program::MAX_BYTES as u64,
        "fixture interpreter must satisfy the unchanged production input bound"
    );
    let evidence = fixture.path().join(case);
    let result = Command::new("python")
        .current_dir(&root)
        .arg(root.join("scripts/verify_research_interrupt_active.py"))
        .arg("--binary")
        .arg(env!("CARGO_BIN_EXE_ghost-research"))
        .arg("--fixture-python")
        .arg(&interpreter)
        .arg("--benchmark-root")
        .arg(root.join("research/context-selection"))
        .arg("--output")
        .arg(&evidence)
        .args(["--broker", case])
        .creation_flags(0x0000_0010) // CREATE_NEW_CONSOLE: never signal the user's console.
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "private-console broker: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let receipt: serde_json::Value =
        serde_json::from_slice(&std::fs::read(evidence.join("receipt.json")).unwrap()).unwrap();
    assert_eq!(receipt["passed"], true);
    let checks = receipt["checks"].as_array().unwrap();
    assert!(checks.iter().all(|check| check["passed"] == true));
    assert!(checks
        .iter()
        .any(|check| check["name"] == isolation_check && check["passed"] == true));
    assert!(checks
        .iter()
        .any(|check| check["name"] == "durable_cancelled_report" && check["passed"] == true));
}
