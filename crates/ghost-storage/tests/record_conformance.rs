use ghost_storage::{read_record, stage_record, RecordKey, StableLock};
use std::time::Duration;

#[test]
fn keys_reject_paths_and_ambiguous_names() {
    for invalid in [
        "", ".", "..", "a/b", "a\\b", "a:b", "a b", "é", "CON", "nul", "a.",
    ] {
        assert!(RecordKey::parse(invalid).is_err(), "accepted {invalid}");
    }
    assert!(RecordKey::parse("study-001").is_ok());
    assert!(RecordKey::parse(&"a".repeat(129)).is_err());
}

#[test]
fn staged_bytes_are_not_visible_until_publish_and_replace_whole_record() {
    let root = tempfile::tempdir().unwrap();
    let key = RecordKey::parse("study-001").unwrap();
    let first = stage_record(root.path(), &key, b"old", 3).unwrap();
    assert!(!root.path().join("study-001.json").exists());
    first.publish().unwrap();
    assert_eq!(read_record(root.path(), &key, 3).unwrap(), b"old");
    let next = stage_record(root.path(), &key, b"new", 3).unwrap();
    assert_eq!(read_record(root.path(), &key, 3).unwrap(), b"old");
    next.publish().unwrap();
    assert_eq!(read_record(root.path(), &key, 3).unwrap(), b"new");
}

#[test]
fn oversize_and_foreign_temps_are_preserved() {
    let root = tempfile::tempdir().unwrap();
    let key = RecordKey::parse("study-001").unwrap();
    let foreign = root.path().join(".study-001.foreign.tmp");
    std::fs::write(&foreign, b"evidence").unwrap();
    assert!(stage_record(root.path(), &key, b"four", 3).is_err());
    assert_eq!(std::fs::read(&foreign).unwrap(), b"evidence");
    let staged = stage_record(root.path(), &key, b"abc", 3).unwrap();
    let own_path = staged.path().to_owned();
    drop(staged);
    assert!(!own_path.exists());
    assert!(foreign.exists());
}

#[test]
fn bounded_read_detects_oversize() {
    let root = tempfile::tempdir().unwrap();
    let key = RecordKey::parse("study-001").unwrap();
    stage_record(root.path(), &key, b"four", 4)
        .unwrap()
        .publish()
        .unwrap();
    assert!(read_record(root.path(), &key, 3).is_err());
}

#[tokio::test]
async fn held_lock_is_busy_and_never_unlinked() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(".study-001.lock");
    let first = StableLock::acquire(&path, Duration::from_millis(100))
        .await
        .unwrap();
    assert!(StableLock::acquire(&path, Duration::from_millis(20))
        .await
        .is_err());
    drop(first);
    assert!(path.exists());
    let next = StableLock::acquire(&path, Duration::from_millis(100))
        .await
        .unwrap();
    drop(next);
    assert!(path.exists());
}

#[test]
fn child_lock_probe() {
    if let Some(path) = std::env::var_os("GHOST_STORAGE_PROBE_LOCK") {
        assert!(StableLock::try_acquire(std::path::Path::new(&path)).is_err());
    }
}

#[test]
fn distinct_process_observes_owned_kernel_lock() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(".study-001.lock");
    let owner = StableLock::try_acquire(&path).unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_lock_probe", "--nocapture"])
        .env("GHOST_STORAGE_PROBE_LOCK", &path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    drop(owner);
    assert!(StableLock::try_acquire(&path).is_ok());
}
