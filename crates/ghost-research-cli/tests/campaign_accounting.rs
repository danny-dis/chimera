use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn cli(store: &Path, args: &[&str], fault: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ghost-research"));
    command
        .args(args)
        .arg("--store")
        .arg(store)
        .args(["--study-id", "accounting"]);
    if fault {
        command.env("GHOST_RESEARCH_TEST_FAILPOINT", "after_begin");
    }
    command.output().unwrap()
}
fn initialize(store: &Path) {
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(python.status.success());
    let python = String::from_utf8(python.stdout).unwrap();
    let benchmark = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/context-selection")
        .canonicalize()
        .unwrap();
    let output = cli(
        store,
        &[
            "init",
            "--benchmark-root",
            benchmark.to_str().unwrap(),
            "--python",
            python.trim(),
        ],
        false,
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
#[test]
fn legacy_created_campaign_is_inspectable_but_refused_before_begin() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("store");
    initialize(&root);
    let path = root.join("accounting.json");
    let mut snapshot: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    snapshot["events"][0]["campaign"]["event"]["kind"] = "configure".into();
    snapshot["events"][0]["campaign"]["event"]
        .as_object_mut()
        .unwrap()
        .remove("confirmation_dataset")
        .expect("scheduled fixture must contain its versioned confirmation field");
    std::fs::write(&path, serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let before = std::fs::read(&path).unwrap();
    let status = cli(&root, &["status"], false);
    assert!(status.status.success());
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["report_capacity_bytes"], 0);
    let output = cli(&root, &["run", "--allow-trusted-local"], true);
    assert_eq!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("legacy accounting"));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!root.join("runs/accounting").exists());
}
#[test]
fn completed_cli_report_bytes_are_in_authoritative_evidence_total() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("store");
    initialize(&root);
    let output = cli(&root, &["run", "--allow-trusted-local"], false);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let output = cli(&root, &["status"], false);
    assert!(output.status.success());
    let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["report"], report);
    assert!(status["report_capacity_bytes"].as_u64().unwrap() > 0);
    let report_bytes = serde_json::to_vec(&report).unwrap().len() as u64;
    assert_eq!(
        status["reserved_bytes"].as_u64().unwrap(),
        report["reserved_bytes"].as_u64().unwrap() + report_bytes
    );
}
