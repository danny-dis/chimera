use ghost_research::campaign::adaptive::AdaptivePolicy;
use ghost_research::program::{self, bundle::InitOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

fn inputs() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let inputs = dir.path().join("inputs");
    std::fs::create_dir(&inputs).unwrap();
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/context-selection");
    for name in [
        "baseline.json",
        "benchmark.json",
        "ranker.py",
        "evaluator.py",
        "protocol.py",
    ] {
        std::fs::copy(original.join(name), inputs.join(name)).unwrap();
    }
    let result = Command::new("python")
        .args(["-c", "import sys; print(sys.executable)"])
        .output()
        .unwrap();
    assert!(result.status.success());
    (
        dir,
        inputs,
        String::from_utf8(result.stdout).unwrap().trim().into(),
    )
}
fn policy() -> AdaptivePolicy {
    AdaptivePolicy {
        schema_version: 1,
        endpoint: "http://127.0.0.1:11434/v1/chat/completions".into(),
        model: "not-invoked".into(),
        max_proposals: 1,
        max_proposal_time_ms: 1000,
    }
}
fn initialize(
    root: &Path,
    inputs: PathBuf,
    python: PathBuf,
) -> program::ProgramResult<serde_json::Value> {
    program::bundle::init_adaptive(
        InitOptions {
            store: root.into(),
            study_id: "adaptive-contract".into(),
            benchmark_root: inputs,
            python,
            exploration_root: None,
            confirmation_root: None,
        },
        policy(),
    )
}
#[test]
fn adaptive_init_does_not_require_an_unused_search_grid() {
    let (dir, inputs, python) = inputs();
    let result = initialize(&dir.path().join("store"), inputs, python);
    assert!(
        result.is_ok(),
        "unused finite grid blocked adaptive initialization: {result:?}"
    );
    let value = result.unwrap();
    assert_eq!(value["snapshot"]["plan"]["budgets"]["max_candidates"], 1);
    assert!(!dir.path().join("store/runs").exists());
}
#[test]
fn cancelled_adaptive_campaign_preserves_policy_counts_and_limitations() {
    let (dir, inputs, python) = inputs();
    let original = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/context-selection/search-space.json");
    std::fs::copy(original, inputs.join("search-space.json")).unwrap();
    let root = dir.path().join("store");
    initialize(&root, inputs, python).unwrap();
    let value = program::cancel(&root, "adaptive-contract").unwrap();
    assert_eq!(value["report"]["status"], "cancelled");
    assert_eq!(
        value["report"]["adaptive"]["policy"]["model"],
        "not-invoked"
    );
    assert_eq!(value["report"]["adaptive"]["proposal_attempts"], 0);
    assert_eq!(value["report"]["adaptive"]["real_model_qualified"], false);
    assert_eq!(
        value["report"]["adaptive"]["model_server_work_completion"],
        "unmeasured"
    );
    assert!(value["report"]["controller_model_calls"].is_null());
    assert!(!root.join("runs").exists());
    let out = dir.path().join("export");
    program::export(&root, "adaptive-contract", &out).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
    assert_eq!(saved, value["report"]);
}
#[test]
fn capabilities_disclose_opt_in_loopback_transport_without_claiming_model_readiness() {
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-research"))
        .arg("capabilities")
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["network_or_model_calls"], true);
    assert_eq!(
        value["model_transport"]["scope"],
        "explicit_opt_in_ipv4_loopback"
    );
    assert_eq!(value["model_transport"]["default_enabled"], false);
    assert_eq!(value["autonomous_model_research"], false);
    assert_eq!(value["full_m0_accepted"], false);
}

#[test]
fn malformed_empty_and_oversized_unused_grids_do_not_change_adaptive_admission() {
    for contents in [
        b"{".to_vec(),
        b"{\"candidates\":[]}".to_vec(),
        vec![b'x'; program::MAX_BYTES + 1],
    ] {
        let (dir, inputs, python) = inputs();
        std::fs::write(inputs.join("search-space.json"), contents).unwrap();
        let manual_root = dir.path().join("manual");
        let manual = program::bundle::init(InitOptions {
            store: manual_root.clone(),
            study_id: "manual".into(),
            benchmark_root: inputs.clone(),
            python: python.clone(),
            exploration_root: None,
            confirmation_root: None,
        });
        assert!(manual.is_err(), "manual grid admission was weakened");
        assert!(!manual_root.exists());
        let adaptive = initialize(&dir.path().join("adaptive"), inputs, python).unwrap();
        assert_eq!(adaptive["snapshot"]["plan"]["budgets"]["max_candidates"], 1);
        assert_eq!(adaptive["attempts"], 0);
    }
}

#[test]
fn adaptive_mode_still_rejects_an_invalid_baseline_before_store_writes() {
    let (dir, inputs, python) = inputs();
    std::fs::write(inputs.join("baseline.json"), b"{}").unwrap();
    let root = dir.path().join("store");
    assert!(initialize(&root, inputs, python).is_err());
    assert!(!root.exists());
}
