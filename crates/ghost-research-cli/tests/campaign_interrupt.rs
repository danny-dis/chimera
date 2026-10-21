#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const STUDY_ID: &str = "ctrl-break";
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

fn cli(root: &Path, command: &str) -> Command {
    let mut command_line = Command::new(env!("CARGO_BIN_EXE_ghost-research"));
    command_line
        .arg(command)
        .args(["--store"])
        .arg(root)
        .args(["--study-id", STUDY_ID]);
    command_line
}

fn execute(root: &Path, command: &str) -> Output {
    cli(root, command).output().unwrap()
}

fn initialize(root: &Path) {
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(python.status.success());
    let benchmark = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/context-selection")
        .canonicalize()
        .unwrap();
    let initialized = cli(root, "init")
        .arg("--benchmark-root")
        .arg(benchmark)
        .arg("--python")
        .arg(String::from_utf8(python.stdout).unwrap().trim())
        .output()
        .unwrap();
    assert!(
        initialized.status.success(),
        "{}",
        String::from_utf8_lossy(&initialized.stderr)
    );
}

fn ctrl_break(root: &Path, fixture: &Path, phase: &str) -> serde_json::Value {
    use std::os::windows::process::CommandExt;

    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/verify_research_interrupt.py")
        .canonicalize()
        .unwrap();
    let stdout = fixture.join(format!("{phase}-run.json"));
    let stderr = fixture.join(format!("{phase}-run.stderr"));
    let output = Command::new("python")
        .arg(script)
        .arg("--binary")
        .arg(env!("CARGO_BIN_EXE_ghost-research"))
        .arg("--store")
        .arg(root)
        .arg("--study-id")
        .arg(STUDY_ID)
        .arg("--phase")
        .arg(phase)
        .arg("--stdout")
        .arg(&stdout)
        .arg("--stderr")
        .arg(&stderr)
        .arg("--deadline-seconds")
        .arg("20")
        .creation_flags(CREATE_NEW_CONSOLE)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "broker stderr: {}\nrun stderr: {}",
        String::from_utf8_lossy(&output.stderr),
        std::fs::read_to_string(&stderr).unwrap_or_else(|_| "<missing>".into())
    );
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&stdout).unwrap()).unwrap();
    assert_eq!(report["status"], "cancelled");
    report
}

fn assert_persisted_and_exported(root: &Path, fixture: &Path, report: &serde_json::Value) {
    let status = execute(root, "status");
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["status"], "cancelled");
    assert_eq!(status["report"], *report, "final report was not persisted");

    let export_dir = fixture.join("export");
    let exported = cli(root, "export")
        .arg("--output")
        .arg(&export_dir)
        .output()
        .unwrap();
    assert!(
        exported.status.success(),
        "{}",
        String::from_utf8_lossy(&exported.stderr)
    );
    let exported_report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(export_dir.join("report.json")).unwrap()).unwrap();
    assert_eq!(exported_report, *report, "export differs from final report");
}

fn interrupt_before_admission(phase: &str) {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("store");
    initialize(&root);
    let report = ctrl_break(&root, fixture.path(), phase);
    let trial = root.join("runs").join(STUDY_ID).join("baseline");
    assert!(
        !trial.join(format!("{phase}-birth.json")).exists(),
        "{phase} stage was born after durable cancellation"
    );
    if phase == "evaluator" {
        assert!(trial.join("ranker-birth.json").exists());
    }
    assert_persisted_and_exported(&root, fixture.path(), &report);
}

#[test]
fn ctrl_break_before_ranker_admission_persists_cancellation_without_ranker_birth() {
    interrupt_before_admission("ranker");
}

#[test]
fn ctrl_break_before_evaluator_admission_persists_cancellation_without_evaluator_birth() {
    interrupt_before_admission("evaluator");
}
