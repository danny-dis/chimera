use ghost_research::campaign::adaptive::AdaptivePolicy;
use ghost_research::program::{self, bundle::InitOptions, harness::Policy};
use std::path::{Path, PathBuf};
use std::process::Command;

fn options(root: &Path, id: &str) -> InitOptions {
    let output = Command::new("python")
        .args(["-c", "import sys; print(sys.executable)"])
        .output()
        .unwrap();
    assert!(output.status.success());
    InitOptions {
        store: root.into(),
        study_id: id.into(),
        benchmark_root: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../research/context-selection"),
        python: String::from_utf8(output.stdout).unwrap().trim().into(),
        exploration_root: None,
        confirmation_root: None,
    }
}
fn adaptive() -> AdaptivePolicy {
    AdaptivePolicy {
        schema_version: 1,
        endpoint: "http://127.0.0.1:11434/v1/chat/completions".into(),
        model: "not-invoked".into(),
        max_proposals: 3,
        max_proposal_time_ms: 1000,
    }
}
fn policy() -> Policy {
    Policy {
        schema_version: 1,
        rounds: 1,
        experience_studies: vec![],
    }
}

#[test]
fn harness_initialization_freezes_metadata_without_dispatching() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("store");
    let value =
        program::bundle::init_harness(options(&root, "harness"), adaptive(), policy()).unwrap();
    assert_eq!(value["attempts"], 0);
    let (_, frozen) = program::bundle::load(&root, "harness").unwrap();
    assert!(frozen.files.contains_key("harness.json"));
    assert!(!root.join("runs").exists());
}

#[test]
fn policy_budget_mismatch_is_rejected_before_store_creation() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("store");
    let mut wrong = policy();
    wrong.rounds = 2;
    assert!(program::bundle::init_harness(options(&root, "harness"), adaptive(), wrong).is_err());
    assert!(!root.exists());
}

#[test]
fn missing_experience_is_rejected_without_creating_a_store() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("store");
    let mut wrong = policy();
    wrong.experience_studies.push("missing".into());
    assert!(program::bundle::init_harness(options(&root, "harness"), adaptive(), wrong).is_err());
    assert!(!root.exists(), "invalid experience caused store creation");
}

#[test]
fn cli_requires_an_explicit_proposer_for_harness_mode() {
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-research"))
        .args([
            "init",
            "--store",
            "unused",
            "--study-id",
            "harness",
            "--benchmark-root",
            "unused",
            "--python",
            "unused",
            "--harness-policy",
            "unused",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("--proposer-config"));
}

#[test]
fn cancellation_before_dispatch_retains_mode_without_claiming_a_baseline_result() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("store");
    program::bundle::init_harness(options(&root, "harness"), adaptive(), policy()).unwrap();
    let value = program::cancel(&root, "harness").unwrap();
    assert_eq!(value["report"]["status"], "cancelled");
    assert_eq!(value["report"]["harness"]["metadata_valid"], true);
    assert_eq!(value["report"]["harness"]["experience_available"], false);
    assert!(value["report"]["harness"]["baseline_retained"].is_null());
    assert!(!root.join("runs").exists());
}
