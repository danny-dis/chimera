use std::process::Command;

#[test]
fn bounded_parallelism_is_explicit_and_serial_by_default() {
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workflow", "run", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("--max-workers"));
    assert!(help.contains("[default: 1]"));
    assert!(help.contains("integration remains serial"));
}

#[test]
fn invalid_parallelism_is_rejected_before_loading_inputs_or_dispatching() {
    for limit in ["0", "3", "256", "-1", "two"] {
        let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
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
                "--allow-trusted-local",
                "--max-workers",
                limit,
            ])
            .output()
            .unwrap();
        assert!(!output.status.success(), "accepted {limit}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("max-workers") || error.contains("unexpected argument"),
            "{error}"
        );
        assert!(
            !error.contains("os error"),
            "loaded inputs before rejecting limit: {error}"
        );
    }
}
