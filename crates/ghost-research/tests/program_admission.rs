use ghost_research::program::{self, bundle::InitOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
fn setup(mutate: impl FnOnce(&mut serde_json::Value)) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let inputs = root.path().join("inputs");
    std::fs::create_dir(&inputs).unwrap();
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/context-selection");
    for name in [
        "ranker.py",
        "evaluator.py",
        "protocol.py",
        "baseline.json",
        "search-space.json",
    ] {
        std::fs::copy(original.join(name), inputs.join(name)).unwrap();
    }
    let mut b: serde_json::Value =
        serde_json::from_slice(&std::fs::read(original.join("benchmark.json")).unwrap()).unwrap();
    mutate(&mut b);
    std::fs::write(
        inputs.join("benchmark.json"),
        serde_json::to_vec(&b).unwrap(),
    )
    .unwrap();
    let out = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(out.status.success());
    (
        root,
        inputs,
        String::from_utf8(out.stdout).unwrap().trim().into(),
    )
}
fn rejects(mutate: impl FnOnce(&mut serde_json::Value)) {
    let (root, inputs, python) = setup(mutate);
    let store = root.path().join("store");
    let result = program::bundle::init(InitOptions {
        store: store.clone(),
        study_id: "invalid-input".into(),
        benchmark_root: inputs,
        python,
        exploration_root: None,
        confirmation_root: None,
    });
    assert!(
        result.is_err(),
        "registered adapter cannot execute this benchmark, but init admitted it"
    );
    assert!(!store.exists(), "invalid input created durable run state");
}
#[test]
fn init_rejects_unsupported_context_budget_before_writing_state() {
    rejects(|b| b["context_byte_budget"] = 1.into());
}
#[test]
fn init_rejects_duplicate_obligations_before_writing_state() {
    rejects(|b| {
        let duplicate = b["queries"][0]["obligations"][0].clone();
        b["queries"][0]["obligations"]
            .as_array_mut()
            .unwrap()
            .push(duplicate);
    });
}
#[test]
fn init_rejects_query_count_above_registered_adapter() {
    rejects(|b| {
        let query = b["queries"][0].clone();
        let queries = b["queries"].as_array_mut().unwrap();
        while queries.len() < 129 {
            let mut q = query.clone();
            q["id"] = format!("extra-{}", queries.len()).into();
            queries.push(q);
        }
    });
}
