mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;
#[test]
fn scheduled_configuration_reserves_snapshot_registry_and_staging_payloads() {
    let plan = support::plan();
    let mut cx = CampaignProjection::default();
    cx.apply(
        &plan,
        &CampaignEvent::ConfigureScheduled {
            manifest: ArtifactRef {
                digest: artifact_digest(b"manifest"),
                byte_len: 8,
            },
            started_ms: 100,
            evidence_limit: 1024 * 1024 * 1024,
            bundle_bytes: 100,
            confirmation_dataset: None,
        },
    )
    .unwrap();
    assert!(
        cx.reserved_bytes() >= 100 + 64 * 1024 * 1024,
        "disk accounting must cover snapshot/staging/registry, not just artifact payloads"
    );
}

fn payload_bytes(root: &std::path::Path) -> u64 {
    std::fs::read_dir(root)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            if e.file_type().unwrap().is_dir() {
                payload_bytes(&e.path())
            } else {
                e.metadata().unwrap().len()
            }
        })
        .sum()
}
#[test]
fn busy_initialization_cannot_publish_unaccounted_orphan_blobs() {
    use ghost_research::program::bundle::{init, InitOptions};
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("input");
    std::fs::create_dir(&input).unwrap();
    let original = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/context-selection");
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
    let python = std::process::Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(python.status.success());
    let python = std::path::PathBuf::from(String::from_utf8(python.stdout).unwrap().trim());
    let root = temp.path().join("store");
    let options = |id: &str| InitOptions {
        store: root.clone(),
        study_id: id.into(),
        benchmark_root: input.clone(),
        python: python.clone(),
        exploration_root: None,
        confirmation_root: None,
    };
    init(options("first")).unwrap();
    let store = ghost_research::adapters::file_store::FileStudyStore::open(
        &root,
        ghost_research::program::SNAPSHOT_BYTES,
    )
    .unwrap();
    let _owner = store.try_own("first").unwrap();
    let mut config: serde_json::Value =
        serde_json::from_slice(&std::fs::read(input.join("baseline.json")).unwrap()).unwrap();
    config["min_match_score"] = serde_json::json!(999999);
    std::fs::write(
        input.join("baseline.json"),
        serde_json::to_vec(&config).unwrap(),
    )
    .unwrap();
    let before = payload_bytes(&root);
    assert!(init(options("busy-second")).is_err());
    assert_eq!(
        payload_bytes(&root),
        before,
        "busy ownership must reject before any new content publication"
    );
    assert!(!root.join("busy-second.json").exists());
}
