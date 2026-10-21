mod support;
use ghost_research::adapters::file_store::FileStudyStore;
use ghost_research::program::{self, bundle::InitOptions, RunOptions};
use ghost_research::state::StudyStatus;
use ghost_storage::StableLock;
use std::process::Command;
use std::time::Duration;

#[test]
fn control_cancellation_survives_brief_record_lock_contention() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    store.create(support::plan()).unwrap();
    let lock = StableLock::try_acquire(&root.path().join(".study-1.lock")).unwrap();
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        drop(lock);
    });
    let result = program::cancel(root.path(), "study-1");
    release.join().unwrap();
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        store.load("study-1").unwrap().status(),
        StudyStatus::Cancelled
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn durable_cancellation_stops_active_capture_and_prevents_later_dispatch() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("store");
    let benchmark = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/context-selection")
        .canonicalize()
        .unwrap();
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(python.status.success());
    let python = String::from_utf8(python.stdout).unwrap();
    program::bundle::init(InitOptions {
        store: path.clone(),
        study_id: "cancel-live".into(),
        benchmark_root: benchmark,
        python: python.trim().into(),
        exploration_root: None,
        confirmation_root: None,
    })
    .unwrap();
    let owned = path.clone();
    let task = tokio::spawn(async move {
        program::run(RunOptions {
            store: owned,
            study_id: "cancel-live".into(),
            allow_trusted_local: true,
        })
        .await
    });
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    let raw = path.join("runs/cancel-live/baseline/ranker-stdout.bin");
    let birth = path.join("runs/cancel-live/baseline/ranker-birth.json");
    while std::fs::read(&birth)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .is_none()
    {
        assert!(
            tokio::time::Instant::now() < deadline,
            "capture did not start"
        );
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    program::cancel(&path, "cancel-live").unwrap();
    let born: serde_json::Value = serde_json::from_slice(&std::fs::read(&birth).unwrap()).unwrap();
    assert!(
        born["process_id"].is_u64(),
        "no actual process birth was observed"
    );
    let result = tokio::time::timeout(Duration::from_secs(15), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(result["status"], "cancelled");
    assert!(raw.is_file(), "raw evidence was deleted");
    let store = FileStudyStore::open(&path, program::SNAPSHOT_BYTES).unwrap();
    let state = store.load("cancel-live").unwrap();
    assert_eq!(state.status(), StudyStatus::Cancelled);
    let attempts = ghost_research::campaign::project(&state).unwrap().attempts;
    assert_eq!(attempts.len(), 1, "cancellation allowed a later dispatch");
    assert!(!attempts["baseline"].successful);
}
