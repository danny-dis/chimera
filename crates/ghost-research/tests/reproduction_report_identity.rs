use ghost_research::program::{self, bundle::InitOptions, RunOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

#[tokio::test]
async fn linked_reproduction_returns_exact_persisted_and_exported_report() {
    let fixture = tempfile::tempdir().unwrap();
    let input = fixture.path().join("input");
    std::fs::create_dir(&input).unwrap();
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/context-selection");
    for name in [
        "ranker.py",
        "evaluator.py",
        "protocol.py",
        "benchmark.json",
        "baseline.json",
        "search-space.json",
    ] {
        std::fs::copy(original.join(name), input.join(name)).unwrap();
    }
    let mut grid: serde_json::Value =
        serde_json::from_slice(&std::fs::read(input.join("search-space.json")).unwrap()).unwrap();
    grid["candidates"].as_array_mut().unwrap().truncate(1);
    std::fs::write(
        input.join("search-space.json"),
        serde_json::to_vec(&grid).unwrap(),
    )
    .unwrap();
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(python.status.success());
    let python = PathBuf::from(String::from_utf8(python.stdout).unwrap().trim());
    let store = fixture.path().join("store");
    program::bundle::init(InitOptions {
        store: store.clone(),
        study_id: "parent".into(),
        benchmark_root: input,
        python,
        exploration_root: None,
        confirmation_root: None,
    })
    .unwrap();
    let report = program::run(RunOptions {
        store: store.clone(),
        study_id: "parent".into(),
        allow_trusted_local: true,
    })
    .await
    .unwrap();
    assert_eq!(report["status"], "completed");
    let original = std::fs::read(store.join("parent.json")).unwrap();
    let reproduced = program::reproduce(&store, "parent", "replica", true)
        .await
        .unwrap();
    let status = program::status(&store, "replica").unwrap();
    assert_eq!(
        reproduced, status["report"],
        "linked reproduction must not mutate the return value after report publication"
    );
    assert_eq!(reproduced["parent_study"], "parent");
    assert_eq!(reproduced["original_finding_mutated"], false);
    let output = fixture.path().join("export");
    program::export(&store, "replica", &output).unwrap();
    let exported: serde_json::Value =
        serde_json::from_slice(&std::fs::read(output.join("report.json")).unwrap()).unwrap();
    assert_eq!(exported, reproduced);
    assert_eq!(std::fs::read(store.join("parent.json")).unwrap(), original);
}
