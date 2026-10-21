use std::process::{Command, Output};
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ghost-research"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn init_captures_real_inputs_and_check_remains_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("study");
    let benchmark = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/context-selection")
        .canonicalize()
        .unwrap();
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    let python = String::from_utf8(python.stdout).unwrap();
    let output = cli(&[
        "init",
        "--study-id",
        "journey",
        "--benchmark-root",
        benchmark.to_str().unwrap(),
        "--python",
        python.trim(),
        "--store",
        root.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = cli(&[
        "status",
        "--store",
        root.to_str().unwrap(),
        "--study-id",
        "journey",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["status"], "created");
    let output = cli(&[
        "run",
        "--store",
        root.to_str().unwrap(),
        "--study-id",
        "journey",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let output = cli(&[
        "run",
        "--store",
        root.to_str().unwrap(),
        "--study-id",
        "journey",
        "--allow-trusted-local",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["finding"]["adoption_eligible"], false);
    assert_eq!(value["reproduction"]["matches"], true);
    let output = cli(&[
        "run",
        "--store",
        root.to_str().unwrap(),
        "--study-id",
        "journey",
        "--allow-trusted-local",
    ]);
    assert!(!output.status.success());
    let output = cli(&[
        "export",
        "--store",
        root.to_str().unwrap(),
        "--study-id",
        "journey",
        "--output",
        dir.path().join("export").to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.path().join("export/report.json").is_file());
    assert!(dir.path().join("export/report.md").is_file());
}
