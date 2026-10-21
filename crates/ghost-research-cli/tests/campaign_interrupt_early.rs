#![cfg(windows)]

use std::path::PathBuf;
use std::process::Command;

#[test]
fn signals_before_first_execution_poll_do_not_start_work_or_lose_saved_cancellation() {
    let fixture = tempfile::tempdir().unwrap();
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let output = fixture.path().join("early-signal");
    let result = Command::new("python")
        .arg(repository.join("scripts/verify_research_interrupt_early.py"))
        .arg("--binary")
        .arg(env!("CARGO_BIN_EXE_ghost-research"))
        .arg("--benchmark-root")
        .arg(repository.join("research/context-selection"))
        .arg("--output")
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}\nrun: {}\nreproduce: {}",
        String::from_utf8_lossy(&result.stderr),
        std::fs::read_to_string(output.join("run.stderr")).unwrap_or_default(),
        std::fs::read_to_string(output.join("reproduce.stderr")).unwrap_or_default(),
    );
    let receipt: serde_json::Value =
        serde_json::from_slice(&std::fs::read(output.join("receipt.json")).unwrap()).unwrap();
    assert_eq!(receipt["passed"], true);
    assert_eq!(receipt["complete"], true);
    assert_eq!(receipt["cases"].as_array().unwrap().len(), 2);
}
