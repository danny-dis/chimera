mod support;

use ghost_research::adapters::file_store::FileStudyStore;
use ghost_research::state::{StudyEvent, StudySnapshot, StudyStatus};

#[test]
fn bounded_snapshots_reserve_bytes_for_cancellation() {
    let root = tempfile::tempdir().unwrap();
    let initial = StudySnapshot::new(support::plan()).unwrap();
    let running = initial.apply(StudyEvent::Begin).unwrap();
    let limit = serde_json::to_vec(&running.apply(StudyEvent::Cancel).unwrap())
        .unwrap()
        .len();
    let too_small = FileStudyStore::open(
        root.path().join("small"),
        serde_json::to_vec(&initial).unwrap().len(),
    )
    .unwrap();
    assert!(too_small.create(support::plan()).is_err());
    let store = FileStudyStore::open(root.path().join("fit"), limit).unwrap();
    let id = initial.plan().study_id.clone();
    store.create(support::plan()).unwrap();
    let owner = store.try_own(&id).unwrap();
    store.apply(&owner, 0, StudyEvent::Begin).unwrap();
    assert!(store.apply(&owner, 1, support::baseline_prepare()).is_err());
    assert_eq!(store.load(&id).unwrap().revision(), 1);
    assert_eq!(
        store.cancel(&id, 1).unwrap().status(),
        StudyStatus::Cancelled
    );
    let narrower = FileStudyStore::open(
        root.path().join("raw"),
        serde_json::to_vec(&running).unwrap().len(),
    )
    .unwrap();
    std::fs::write(
        root.path().join("raw").join(format!("{id}.json")),
        serde_json::to_vec(&running).unwrap(),
    )
    .unwrap();
    assert!(narrower.load(&id).is_err());
}

#[test]
fn completed_inline_receipts_and_terminal_state_survive_reopen() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let initial = store.create(support::plan()).unwrap();
    let id = initial.plan().study_id.clone();
    let owner = store.try_own(&id).unwrap();
    let baseline = support::baseline_prepare();
    let selection = support::selection_prepare("selection-1");
    let events = [
        StudyEvent::Begin,
        baseline.clone(),
        support::launch("baseline-1"),
        support::recorded(&baseline),
        selection.clone(),
        support::launch("selection-1"),
        support::recorded(&selection),
        StudyEvent::Finish,
    ];
    let mut snapshot = initial;
    for event in events {
        snapshot = store.apply(&owner, snapshot.revision(), event).unwrap();
    }
    assert_eq!(snapshot.status(), StudyStatus::Deferred);
    drop(owner);
    drop(store);
    let reopened = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    assert_eq!(reopened.load(&id).unwrap(), snapshot);
    assert!(reopened.try_own(&id).is_err());
    assert!(reopened.cancel(&id, snapshot.revision()).is_err());
}

#[test]
fn child_exits_after_staging_before_publication() {
    let Some(root) = std::env::var_os("GHOST_RESEARCH_STAGE_ROOT") else {
        return;
    };
    let store = FileStudyStore::open(&root, 1_000_000).unwrap();
    let id = support::plan().study_id;
    let _owner = store.try_own(&id).unwrap();
    let next = store.load(&id).unwrap().apply(StudyEvent::Begin).unwrap();
    let key = ghost_storage::RecordKey::parse(&id).unwrap();
    let _staged = ghost_storage::stage_record(
        std::path::Path::new(&root),
        &key,
        &serde_json::to_vec(&next).unwrap(),
        1_000_000,
    )
    .unwrap();
    // Exit bypasses destructors: synced staging bytes are not an authoritative commit.
    std::process::exit(0);
}

#[test]
fn abrupt_child_exit_preserves_old_snapshot_orphan_and_releases_owner() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let old = store.create(support::plan()).unwrap();
    let id = old.plan().study_id.clone();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_exits_after_staging_before_publication",
            "--nocapture",
        ])
        .env("GHOST_RESEARCH_STAGE_ROOT", root.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let reopened = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    assert_eq!(reopened.load(&id).unwrap(), old);
    let orphan_count = std::fs::read_dir(root.path())
        .unwrap()
        .filter(|entry| {
            entry
                .as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|x| x == "tmp")
        })
        .count();
    assert_eq!(orphan_count, 1);
    let _owner = reopened.try_own(&id).unwrap();
}
