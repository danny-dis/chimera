mod support;

use ghost_research::adapters::file_store::FileStudyStore;
use ghost_research::state::{StudyEvent, StudyStatus};
use std::process::Command;

#[test]
fn child_store_probe() {
    let Some(root) = std::env::var_os("GHOST_RESEARCH_STORE_PROBE") else {
        return;
    };
    let store = FileStudyStore::open(root, 1_000_000).unwrap();
    let id = support::plan().study_id;
    let mode = std::env::var("GHOST_RESEARCH_STORE_MODE").unwrap();
    if mode == "blocked" {
        assert_eq!(store.load(&id).unwrap().revision(), 1);
        assert!(store.try_own(&id).is_err());
        assert!(store.try_own("different-study").is_err());
        store.cancel(&id, 1).unwrap();
    } else {
        let _owner = store.try_own("different-study").unwrap();
    }
}

fn probe(root: &std::path::Path, mode: &str) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_store_probe", "--nocapture"])
        .env("GHOST_RESEARCH_STORE_PROBE", root)
        .env("GHOST_RESEARCH_STORE_MODE", mode)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
}

#[test]
fn real_process_sees_exclusive_store_owner_but_can_read_and_cancel() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let plan = support::plan();
    let id = plan.study_id.clone();
    store.create(plan).unwrap();
    let mut other = support::plan();
    other.study_id = "different-study".into();
    store.create(other).unwrap();
    let owner = store.try_own(&id).unwrap();
    store.apply(&owner, 0, StudyEvent::Begin).unwrap();
    probe(root.path(), "blocked");
    assert_eq!(store.load(&id).unwrap().status(), StudyStatus::Cancelled);
    drop(owner);
    probe(root.path(), "released");
}

#[test]
fn ownership_token_cannot_write_another_store() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let a = FileStudyStore::open(first.path(), 1_000_000).unwrap();
    let b = FileStudyStore::open(second.path(), 1_000_000).unwrap();
    let plan = support::plan();
    let id = plan.study_id.clone();
    a.create(plan.clone()).unwrap();
    b.create(plan).unwrap();
    let owner = a.try_own(&id).unwrap();
    assert!(b.apply(&owner, 0, StudyEvent::Begin).is_err());
    assert_eq!(b.load(&id).unwrap().revision(), 0);
}
