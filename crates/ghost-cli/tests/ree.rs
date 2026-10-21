use ghost_core::ids::JobId;
use ghost_core::runlog::{InvestigationArtifact, InvestigationState, RunEvent, RunLog};
use std::process::Command;

#[test]
fn static_investigation_is_not_displayed_as_build_pass() {
    let root = tempfile::tempdir().unwrap();
    let id = JobId::new();
    let log = RunLog::create_new(root.path().join(".ghost/runs"), &id).unwrap();
    log.append(&RunEvent::RunCreated {
        job_id: id,
        spec_summary: "Static inspection".into(),
    })
    .unwrap();
    log.append(&RunEvent::InvestigationStarted {
        target: "trusted.js".into(),
        evidence_dir: "receipt".into(),
    })
    .unwrap();
    log.append(&RunEvent::InvestigationFinished {
        state: InvestigationState::Complete,
        evidence_id: Some("ev_test".into()),
        error: None,
        artifacts: vec![InvestigationArtifact {
            name: "analysis.stdout".into(),
            bytes: 10,
            sha256: "a".repeat(64),
        }],
    })
    .unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["status", "--repo"])
        .arg(root.path())
        .output()
        .unwrap();
    assert!(status.status.success());
    let status = String::from_utf8(status.stdout).unwrap();
    assert!(status.contains("inspected"), "{status}");
    assert!(!status.contains("in-progress"));
    let show = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["show", &id.to_string(), "--repo"])
        .arg(root.path())
        .output()
        .unwrap();
    assert!(show.status.success());
    let show = String::from_utf8(show.stdout).unwrap();
    assert!(show.contains("investigation_finished"));
    assert!(show.contains("analysis.stdout"));
    assert!(show.contains("runtime_verified=false"));
}

#[test]
fn factory_ree_commands_are_discoverable_without_provider_setup() {
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["ree", "inspect", "--help"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let help = String::from_utf8(output.stdout).unwrap();
    for flag in [
        "--node",
        "--rea",
        "--allowed-root",
        "--target",
        "--repo",
        "--trusted-local",
    ] {
        assert!(help.contains(flag), "{flag} missing");
    }
    assert!(
        !help.contains("--output"),
        "Factory owns evidence placement"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["ree", "verify", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout).unwrap().contains("--repo"));
}
