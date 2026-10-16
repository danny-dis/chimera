use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn cli(root: &Path, command: &str) -> Command {
    let mut cli = Command::new(env!("CARGO_BIN_EXE_ghost-research"));
    cli.args([command, "--store"])
        .arg(root)
        .args(["--study-id", "dispatch-cancel"]);
    cli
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
    let init = cli(root, "init")
        .arg("--benchmark-root")
        .arg(benchmark)
        .arg("--python")
        .arg(String::from_utf8(python.stdout).unwrap().trim())
        .output()
        .unwrap();
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
}
fn race(key: &str) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("store");
    initialize(&root);
    let stdout = temp.path().join("run.json");
    let stderr = temp.path().join("run.stderr");
    let child = cli(&root, "run")
        .arg("--allow-trusted-local")
        .env("GHOST_RESEARCH_TEST_PAUSE_BEFORE_SPAWN", key)
        .stdout(Stdio::from(std::fs::File::create(&stdout).unwrap()))
        .stderr(Stdio::from(std::fs::File::create(&stderr).unwrap()))
        .spawn()
        .unwrap();
    let mut child = Running(child);
    let trial = root.join("runs/dispatch-cancel/baseline");
    let marker = trial.join(format!("{key}-admission-ready"));
    let end = Instant::now() + Duration::from_secs(20);
    while !marker.is_file() {
        assert!(
            Instant::now() < end,
            "dispatch barrier not reached: {}",
            std::fs::read_to_string(&stderr).unwrap()
        );
        assert!(
            child.0.try_wait().unwrap().is_none(),
            "run exited before barrier"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    let cancelled = cli(&root, "cancel").output().unwrap();
    assert!(
        cancelled.status.success(),
        "{}",
        String::from_utf8_lossy(&cancelled.stderr)
    );
    std::fs::write(trial.join(format!("{key}-admission-release")), b"release").unwrap();
    let status = loop {
        if let Some(s) = child.0.try_wait().unwrap() {
            break s;
        }
        assert!(Instant::now() < end, "cancelled run did not finish");
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(
        status.code(),
        Some(3),
        "{}",
        std::fs::read_to_string(&stderr).unwrap()
    );
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(stdout).unwrap()).unwrap();
    assert_eq!(report["status"], "cancelled");
    assert!(
        !trial.join(format!("{key}-birth.json")).exists(),
        "spawn crossed durable cancellation"
    );
    if key == "evaluator" {
        assert!(trial.join("ranker-birth.json").exists());
    }
}
#[test]
fn cancellation_before_ranker_spawn_prevents_process_birth() {
    race("ranker");
}
#[test]
fn cancellation_between_ranker_and_evaluator_prevents_evaluator_birth() {
    race("evaluator");
}

#[test]
fn concurrent_created_cancellation_is_successful_after_other_caller_finalizes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("store");
    initialize(&root);
    let stderr = temp.path().join("second-cancel.stderr");
    let mut second = Running(
        cli(&root, "cancel")
            .env(
                "GHOST_RESEARCH_TEST_PAUSE_AFTER_CANCEL_REQUEST",
                "dispatch-cancel",
            )
            .stdout(Stdio::null())
            .stderr(Stdio::from(std::fs::File::create(&stderr).unwrap()))
            .spawn()
            .unwrap(),
    );
    let end = Instant::now() + Duration::from_secs(20);
    while !root.join(".cancel-dispatch-cancel-request-ready").exists() {
        assert!(
            Instant::now() < end,
            "second cancellation did not reach barrier"
        );
        assert!(second.0.try_wait().unwrap().is_none());
        std::thread::sleep(Duration::from_millis(2));
    }
    let first = cli(&root, "cancel").output().unwrap();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let state: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(state["status"], "cancelled");
    let before = std::fs::read(root.join("dispatch-cancel.json")).unwrap();
    std::fs::write(
        root.join(".cancel-dispatch-cancel-request-release"),
        b"release",
    )
    .unwrap();
    let status = loop {
        if let Some(status) = second.0.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < end, "second cancellation did not finish");
        std::thread::sleep(Duration::from_millis(2));
    };
    assert!(
        status.success(),
        "{}",
        std::fs::read_to_string(stderr).unwrap()
    );
    assert_eq!(
        std::fs::read(root.join("dispatch-cancel.json")).unwrap(),
        before
    );
}
