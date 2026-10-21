mod support;

use ghost_research::adapters::file_store::{FileStudyStore, StoreError};
use ghost_research::state::{StudyEvent, StudyStatus};

#[test]
fn create_reopen_and_compare_and_swap_preserve_history() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let plan = support::plan();
    let id = plan.study_id.clone();
    store.create(plan.clone()).unwrap();
    assert!(matches!(store.create(plan), Err(StoreError::AlreadyExists)));
    let owner = store.try_own(&id).unwrap();
    let next = store.apply(&owner, 0, StudyEvent::Begin).unwrap();
    assert_eq!(next.revision(), 1);
    assert!(matches!(
        store.apply(&owner, 0, StudyEvent::Finish),
        Err(StoreError::Conflict { .. })
    ));
    let reopened = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    assert_eq!(reopened.load(&id).unwrap(), next);
    reopened.cancel(&id, 1).unwrap();
    assert_eq!(store.load(&id).unwrap().status(), StudyStatus::Cancelled);
    assert!(store.apply(&owner, 2, StudyEvent::Begin).is_err());
    drop(owner);
    assert!(store.try_own(&id).is_err());
}

#[test]
fn corrupted_and_mismatched_records_fail_closed_without_overwrite() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let plan = support::plan();
    let id = plan.study_id.clone();
    let snapshot = store.create(plan).unwrap();
    let bytes = serde_json::to_vec(&snapshot).unwrap();
    std::fs::write(root.path().join("different-study.json"), bytes).unwrap();
    assert!(store.load("different-study").is_err());
    let path = root.path().join(format!("{id}.json"));
    std::fs::write(&path, b"{broken").unwrap();
    assert!(store.load(&id).is_err());
    assert!(store.create(support::plan()).is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"{broken");
}

#[test]
fn orphan_stage_is_not_authoritative_and_is_preserved() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let plan = support::plan();
    let id = plan.study_id.clone();
    let old = store.create(plan).unwrap();
    let new = old.apply(StudyEvent::Begin).unwrap();
    let key = ghost_storage::RecordKey::parse(&id).unwrap();
    let staged = ghost_storage::stage_record(
        root.path(),
        &key,
        &serde_json::to_vec(&new).unwrap(),
        1_000_000,
    )
    .unwrap();
    let path = staged.path().to_owned();
    std::mem::forget(staged);
    let reopened = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    assert_eq!(reopened.load(&id).unwrap(), old);
    assert!(path.exists());
}

#[test]
fn byte_limits_and_invalid_keys_reject_without_creating_snapshots() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1).unwrap();
    assert!(store.create(support::plan()).is_err());
    for id in ["../escape", "CON", "", "a/b"] {
        assert!(store.load(id).is_err());
        assert!(store.try_own(id).is_err());
    }
    assert!(!root
        .path()
        .join(format!("{}.json", support::plan().study_id))
        .exists());
}
