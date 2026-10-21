use std::path::Path;
use std::process::{Command, Output};

fn invoke(root: &Path, command: &str, extra: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ghost-research"))
        .arg(command)
        .arg("--store")
        .arg(root)
        .args(["--study-id", "export-accounting"])
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn scheduled_export_cannot_add_unreserved_payload_inside_store() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("store");
    let benchmark = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/context-selection")
        .canonicalize()
        .unwrap();
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(python.status.success());
    let python = String::from_utf8(python.stdout).unwrap();
    let initialized = invoke(
        &root,
        "init",
        &[
            "--benchmark-root".as_ref(),
            benchmark.as_os_str(),
            "--python".as_ref(),
            python.trim().as_ref(),
        ],
    );
    assert!(
        initialized.status.success(),
        "{}",
        String::from_utf8_lossy(&initialized.stderr)
    );
    let cancelled = invoke(&root, "cancel", &[]);
    assert!(cancelled.status.success());
    let before = ghost_research::program::materialization::inventory(&root)
        .unwrap()
        .payload_bytes;
    let destination = root.join("unreserved-export");
    let refused = invoke(
        &root,
        "export",
        &["--output".as_ref(), destination.as_os_str()],
    );
    assert_eq!(
        refused.status.code(),
        Some(2),
        "scheduled export inside accounted root must be refused"
    );
    assert!(!destination.exists());
    assert_eq!(
        ghost_research::program::materialization::inventory(&root)
            .unwrap()
            .payload_bytes,
        before
    );
    let outside = fixture.path().join("outside-export");
    let allowed = invoke(&root, "export", &["--output".as_ref(), outside.as_os_str()]);
    assert!(
        allowed.status.success(),
        "{}",
        String::from_utf8_lossy(&allowed.stderr)
    );
    assert!(outside.join("report.json").is_file());
}
