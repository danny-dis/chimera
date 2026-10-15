use std::path::{Path, PathBuf};
use std::process::{Command, Output};
fn cli(parts: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ghost-research"))
        .args(parts)
        .output()
        .unwrap()
}
fn failed_interpreter(change: bool) {
    let dir = tempfile::tempdir().unwrap();
    let discovery = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(discovery.status.success());
    let python = PathBuf::from(String::from_utf8(discovery.stdout).unwrap().trim());
    let captured = dir.path().join(python.file_name().unwrap());
    std::fs::copy(&python, &captured).unwrap();
    let store = dir.path().join("store");
    let benchmark = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/context-selection")
        .canonicalize()
        .unwrap();
    let output = cli(&[
        "init",
        "--store",
        store.to_str().unwrap(),
        "--study-id",
        "failed-runtime",
        "--benchmark-root",
        benchmark.to_str().unwrap(),
        "--python",
        captured.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    if change {
        std::fs::write(&captured, b"changed qualified interpreter").unwrap();
    } else {
        std::fs::rename(&captured, dir.path().join("interpreter-moved")).unwrap();
    }
    let output = cli(&[
        "run",
        "--store",
        store.to_str().unwrap(),
        "--study-id",
        "failed-runtime",
        "--allow-trusted-local",
    ]);
    assert_eq!(
        output.status.code(),
        Some(4),
        "{} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["status"], "failed");
    assert_eq!(report["finding"]["adoption_eligible"], false);
    let output = cli(&[
        "status",
        "--store",
        store.to_str().unwrap(),
        "--study-id",
        "failed-runtime",
    ]);
    assert!(output.status.success());
    let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["report"], report);
    let output = cli(&[
        "run",
        "--store",
        store.to_str().unwrap(),
        "--study-id",
        "failed-runtime",
        "--allow-trusted-local",
    ]);
    assert!(
        !output.status.success(),
        "failed baseline silently replayed"
    );
}
#[test]
fn missing_interpreter_is_a_persisted_failure_and_nonzero_exit() {
    failed_interpreter(false);
}
#[test]
fn changed_interpreter_is_a_persisted_failure_and_nonzero_exit() {
    failed_interpreter(true);
}
