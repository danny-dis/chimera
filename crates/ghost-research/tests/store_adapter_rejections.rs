mod support;

#[cfg(windows)]
#[path = "support/child.rs"]
mod child;

use ghost_research::adapters::file_store::{FileStudyStore, StoreError};
use ghost_research::state::{StudyEvent, StudySnapshot};
use ghost_research::ResearchError;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;

fn directory_names(root: &Path) -> BTreeSet<OsString> {
    std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect()
}

fn assert_duplicate(error: StoreError) {
    match error {
        StoreError::Contract(ResearchError::Json(error)) => {
            assert!(error.to_string().contains("duplicate JSON key:"), "{error}");
        }
        other => panic!("expected duplicate-key rejection, got {other:?}"),
    }
}

fn assert_oversized(error: StoreError) {
    match error {
        StoreError::Io(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
            assert_eq!(error.to_string(), "record byte limit exceeded");
        }
        other => panic!("expected oversized-record rejection, got {other:?}"),
    }
}

fn assert_link_rejected(error: StoreError) {
    match error {
        StoreError::Io(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            assert!(error.to_string().contains("linked"), "{error}");
        }
        other => panic!("expected linked-path rejection, got {other:?}"),
    }
}

fn assert_corrupt_record_preserved(bytes: &[u8], limit: usize, check: fn(StoreError)) {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), limit).unwrap();
    let initial = store.create(support::plan()).unwrap();
    let id = &initial.plan().study_id;
    let owner = store.try_own(id).unwrap();
    let record = root.path().join(format!("{id}.json"));
    let foreign = root.path().join(format!(".{id}.foreign.tmp"));
    let evidence = b"unpublished foreign evidence\0\xff\r\n";
    std::fs::write(&foreign, evidence).unwrap();
    std::fs::write(&record, bytes).unwrap();
    let names = directory_names(root.path());

    check(store.load(id).unwrap_err());
    check(store.cancel(id, 1).unwrap_err());
    check(
        store
            .apply(&owner, 1, support::baseline_prepare())
            .unwrap_err(),
    );
    assert!(matches!(
        store.create(support::plan()),
        Err(StoreError::AlreadyExists)
    ));
    drop(owner);
    check(store.try_own(id).unwrap_err());
    let reopened = FileStudyStore::open(root.path(), limit).unwrap();
    check(reopened.load(id).unwrap_err());

    assert_eq!(std::fs::read(&record).unwrap(), bytes);
    assert_eq!(std::fs::read(&foreign).unwrap(), evidence);
    assert_eq!(directory_names(root.path()), names);
}

#[test]
fn adapter_rejects_duplicate_keys_at_root_and_nested_plan_without_overwrite() {
    let wire = serde_json::to_string(&support::running()).unwrap();
    let duplicates = [
        wire.replacen(
            "\"schema_version\":1",
            "\"schema_version\":1,\"schema_version\":1",
            1,
        ),
        wire.replacen(
            "\"study_id\":\"study-1\"",
            "\"study_id\":\"study-1\",\"study_id\":\"study-1\"",
            1,
        ),
    ];
    for bytes in duplicates {
        assert_ne!(bytes, wire);
        // A collapsing JSON parser would admit this otherwise valid history.
        let value: serde_json::Value = serde_json::from_slice(bytes.as_bytes()).unwrap();
        assert_eq!(
            serde_json::from_value::<StudySnapshot>(value).unwrap(),
            support::running()
        );
        assert_corrupt_record_preserved(bytes.as_bytes(), 1_000_000, assert_duplicate);
    }
}

#[test]
fn adapter_rejects_valid_json_one_byte_over_record_limit_without_overwrite() {
    let snapshot = support::running();
    let limit = serde_json::to_vec(&snapshot.apply(StudyEvent::Cancel).unwrap())
        .unwrap()
        .len();
    let mut bytes = serde_json::to_vec(&snapshot).unwrap();
    assert!(bytes.len() < limit);
    bytes.resize(limit + 1, b' ');
    assert_eq!(bytes.len(), limit + 1);
    assert_eq!(
        serde_json::from_slice::<StudySnapshot>(&bytes).unwrap(),
        snapshot
    );
    assert_corrupt_record_preserved(&bytes, limit, assert_oversized);
}

fn directory_link(link: &Path, target: &Path) {
    #[cfg(windows)]
    {
        let mut command = std::process::Command::new("cmd.exe");
        command
            .args(["/d", "/c", "mklink", "/J"])
            .arg(link)
            .arg(target);
        let mut child = child::OwnedChild::spawn(&mut command, std::time::Duration::from_secs(10))
            .expect("creating a real Windows junction must not be skipped");
        let (status, output) = child.finish().expect("junction command did not complete");
        assert!(status.success(), "mklink /J failed: {status}; {output}");
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    assert_link_exists(link);
}

fn assert_link_exists(path: &Path) {
    let metadata = std::fs::symlink_metadata(path).unwrap();
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        assert_ne!(metadata.file_attributes() & 0x400, 0, "not a reparse point");
    }
    #[cfg(not(windows))]
    assert!(metadata.file_type().is_symlink());
}

#[test]
fn linked_store_root_and_linked_ancestor_reject_without_creating_target_files() {
    let base = tempfile::tempdir().unwrap();
    let target = base.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let evidence = b"root target evidence\0\xff";
    std::fs::write(target.join("evidence"), evidence).unwrap();
    let names = directory_names(&target);
    let link = base.path().join("linked-root");
    directory_link(&link, &target);

    for root in [link.clone(), link.join("must-not-be-created")] {
        assert_link_rejected(FileStudyStore::open(root, 1_000_000).unwrap_err());
    }
    assert_link_exists(&link);
    assert_eq!(std::fs::read(target.join("evidence")).unwrap(), evidence);
    assert_eq!(directory_names(&target), names);
}

#[test]
fn root_replaced_by_link_after_open_rejects_reads_and_writes_without_overwrite() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("store");
    let store = FileStudyStore::open(&root, 1_000_000).unwrap();
    let snapshot = store.create(support::plan()).unwrap();
    let id = &snapshot.plan().study_id;
    let moved = base.path().join("moved-store");
    std::fs::rename(&root, &moved).unwrap();
    let bytes = std::fs::read(moved.join(format!("{id}.json"))).unwrap();
    let names = directory_names(&moved);
    directory_link(&root, &moved);

    assert_link_rejected(store.load(id).unwrap_err());
    assert_link_rejected(store.cancel(id, 0).unwrap_err());
    assert_link_rejected(store.try_own(id).unwrap_err());
    assert_link_rejected(store.create(support::plan()).unwrap_err());
    assert_link_exists(&root);
    assert_eq!(
        std::fs::read(moved.join(format!("{id}.json"))).unwrap(),
        bytes
    );
    assert_eq!(directory_names(&moved), names);
}

#[test]
fn record_and_record_lock_links_reject_without_touching_link_or_target() {
    for record_lock in [false, true] {
        let base = tempfile::tempdir().unwrap();
        let root = base.path().join("store");
        let store = FileStudyStore::open(&root, 1_000_000).unwrap();
        let snapshot = store.create(support::plan()).unwrap();
        let id = &snapshot.plan().study_id;
        let owner = store.try_own(id).unwrap();
        let record = root.join(format!("{id}.json"));
        let bytes = std::fs::read(&record).unwrap();
        let link = if record_lock {
            root.join(format!(".{id}.lock"))
        } else {
            record.clone()
        };
        std::fs::remove_file(&link).unwrap();
        let target = base.path().join("target");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("evidence"), &bytes).unwrap();
        directory_link(&link, &target);
        let names = directory_names(&root);
        let target_names = directory_names(&target);

        assert_link_rejected(store.load(id).unwrap_err());
        assert_link_rejected(store.cancel(id, 0).unwrap_err());
        assert_link_rejected(store.apply(&owner, 0, StudyEvent::Begin).unwrap_err());
        if record_lock {
            assert_link_rejected(store.create(support::plan()).unwrap_err());
        } else {
            assert!(matches!(
                store.create(support::plan()),
                Err(StoreError::AlreadyExists)
            ));
        }
        drop(owner);
        assert_link_rejected(store.try_own(id).unwrap_err());
        assert_link_exists(&link);
        assert_eq!(std::fs::read(target.join("evidence")).unwrap(), bytes);
        if record_lock {
            assert_eq!(std::fs::read(&record).unwrap(), bytes);
        }
        assert_eq!(directory_names(&root), names);
        assert_eq!(directory_names(&target), target_names);
    }
}

#[test]
fn campaign_lock_link_rejects_ownership_without_touching_record_or_target() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("store");
    let store = FileStudyStore::open(&root, 1_000_000).unwrap();
    let snapshot = store.create(support::plan()).unwrap();
    let id = &snapshot.plan().study_id;
    let record = root.join(format!("{id}.json"));
    let bytes = std::fs::read(&record).unwrap();
    let target = base.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let evidence = b"campaign lock target evidence\0\xff";
    std::fs::write(target.join("evidence"), evidence).unwrap();
    let link = root.join(".campaign.lock");
    directory_link(&link, &target);
    let names = directory_names(&root);
    let target_names = directory_names(&target);

    assert_link_rejected(store.try_own(id).unwrap_err());
    assert_link_rejected(store.try_own(id).unwrap_err());
    assert_eq!(store.load(id).unwrap(), snapshot);
    assert_link_exists(&link);
    assert_eq!(std::fs::read(&record).unwrap(), bytes);
    assert_eq!(std::fs::read(target.join("evidence")).unwrap(), evidence);
    assert_eq!(directory_names(&root), names);
    assert_eq!(directory_names(&target), target_names);
}
