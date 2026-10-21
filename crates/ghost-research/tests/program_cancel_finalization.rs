use ghost_research::adapters::file_store::FileStudyStore;
use ghost_research::campaign::project;
use ghost_research::program::{self, bundle::InitOptions, RunOptions};
use ghost_research::state::StudyStatus;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

fn initialize(root: &Path) {
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(python.status.success());
    program::bundle::init(InitOptions {
        store: root.into(),
        study_id: "cancel-final".into(),
        benchmark_root: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../research/context-selection")
            .canonicalize()
            .unwrap(),
        python: String::from_utf8(python.stdout).unwrap().trim().into(),
        exploration_root: None,
        confirmation_root: None,
    })
    .unwrap();
}
fn assert_final(root: &Path) {
    let store = FileStudyStore::open(root, program::SNAPSHOT_BYTES).unwrap();
    let snapshot = store.load("cancel-final").unwrap();
    assert_eq!(snapshot.status(), StudyStatus::Cancelled);
    let ledger = project(&snapshot).unwrap();
    assert!(
        ledger.report.is_some(),
        "cancellation discarded its final report"
    );
    assert!(ledger
        .attempts
        .values()
        .all(|a| a.observed && !a.successful));
    let status = program::status(root, "cancel-final").unwrap();
    assert_eq!(status["report"]["status"], "cancelled");
    assert_eq!(status["report"]["finding"]["adoption_eligible"], false);
    let events = serde_json::to_value(snapshot.events()).unwrap();
    let kinds: Vec<_> = events
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            e["campaign"]["event"]["kind"]
                .as_str()
                .unwrap_or("terminal")
        })
        .collect();
    let request = kinds
        .iter()
        .position(|k| *k == "cancel_requested")
        .expect("no durable cancellation intent");
    let conclude = kinds.iter().position(|k| *k == "conclude").unwrap();
    assert!(request < conclude);
    if let Some(observed) = kinds.iter().position(|k| *k == "observed") {
        assert!(request < observed && observed < conclude);
    }
    assert_eq!(events.as_array().unwrap().last().unwrap(), "cancel");
    assert!(snapshot
        .apply(ghost_research::state::StudyEvent::Begin)
        .is_err());
    let export_directory = tempfile::tempdir().unwrap();
    let export = export_directory.path().join("cancel-export");
    program::export(root, "cancel-final", &export).unwrap();
    let exported: serde_json::Value =
        serde_json::from_slice(&std::fs::read(export.join("report.json")).unwrap()).unwrap();
    assert_eq!(exported, status["report"]);
}
#[test]
fn cancelling_unstarted_campaign_persists_report_without_dispatch() {
    let dir = tempfile::tempdir().unwrap();
    initialize(dir.path());
    program::cancel(dir.path(), "cancel-final").unwrap();
    assert_final(dir.path());
    assert!(!dir.path().join("runs").exists());
}
#[tokio::test]
async fn pending_created_request_is_not_terminal_until_owner_can_finalize() {
    let dir = tempfile::tempdir().unwrap();
    initialize(dir.path());
    let store = FileStudyStore::open(dir.path(), program::SNAPSHOT_BYTES).unwrap();
    let owner = store.try_own("cancel-final").unwrap();
    let requested = program::cancel(dir.path(), "cancel-final").unwrap();
    assert_eq!(requested["status"], "cancelling");
    assert_eq!(
        store.load("cancel-final").unwrap().status(),
        StudyStatus::Created
    );
    drop(owner);
    let result = program::run(RunOptions {
        store: dir.path().into(),
        study_id: "cancel-final".into(),
        allow_trusted_local: true,
    })
    .await
    .unwrap();
    assert_eq!(result["status"], "cancelled");
    assert_final(dir.path());
    assert!(!dir.path().join("runs").exists());
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn active_cancellation_settles_cleanup_and_saves_exportable_report() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("store");
    initialize(&root);
    let owned = root.clone();
    let task = tokio::spawn(async move {
        program::run(RunOptions {
            store: owned,
            study_id: "cancel-final".into(),
            allow_trusted_local: true,
        })
        .await
    });
    let birth = root.join("runs/cancel-final/baseline/ranker-birth.json");
    let end = tokio::time::Instant::now() + Duration::from_secs(20);
    while std::fs::read(&birth)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .is_none()
    {
        assert!(tokio::time::Instant::now() < end, "ranker never started");
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    program::cancel(&root, "cancel-final").unwrap();
    let result = tokio::time::timeout(Duration::from_secs(20), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(result["status"], "cancelled");
    assert_final(&root);
    assert!(root
        .join("runs/cancel-final/baseline/ranker-stdout.bin")
        .is_file());
    assert_eq!(
        project(
            &FileStudyStore::open(&root, program::SNAPSHOT_BYTES)
                .unwrap()
                .load("cancel-final")
                .unwrap()
        )
        .unwrap()
        .attempts
        .len(),
        1
    );
}
