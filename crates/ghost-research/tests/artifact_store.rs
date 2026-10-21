use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ghost_research::adapters::artifact_store::FileArtifactStore;
use ghost_research::contracts::Digest;
use ghost_research::evidence::{ArtifactRef, TrialArtifacts};
use ghost_research::identity::artifact_digest;
use ghost_research::ports::ArtifactStore;

fn reference(bytes: &[u8]) -> ArtifactRef {
    ArtifactRef {
        digest: artifact_digest(bytes),
        byte_len: bytes.len() as u64,
    }
}

fn blob(root: &Path, reference: &ArtifactRef) -> PathBuf {
    root.join(format!("{}.json", &reference.digest.as_str()[7..]))
}

#[test]
fn exact_limit_empty_and_overflow_are_bounded() {
    let root = tempfile::tempdir().unwrap();
    assert_eq!(
        FileArtifactStore::open(root.path().join("zero"), 0)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidInput
    );
    assert!(!root.path().join("zero").exists());
    let store = FileArtifactStore::open(root.path(), 3).unwrap();
    for bytes in [b"".as_slice(), b"abc".as_slice()] {
        let stored = store.put(bytes).unwrap();
        assert_eq!(stored, reference(bytes));
        assert_eq!(store.read(&stored).unwrap(), bytes);
    }
    assert_eq!(
        store.put(b"abcd").unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert!(!blob(root.path(), &reference(b"abcd")).exists());
}

#[test]
fn literal_digest_and_length_are_verified_not_just_round_tripped() {
    let root = tempfile::tempdir().unwrap();
    let store = FileArtifactStore::open(root.path(), 8).unwrap();
    let literal = ArtifactRef {
        digest: Digest::parse(
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        )
        .unwrap(),
        byte_len: 3,
    };
    fs::write(blob(root.path(), &literal), b"abc").unwrap();
    assert_eq!(store.read(&literal).unwrap(), b"abc");
    assert_eq!(store.put(b"abc").unwrap(), literal);
    for byte_len in [0, 2, 4] {
        let wrong = ArtifactRef {
            byte_len,
            ..literal.clone()
        };
        assert_eq!(
            store.read(&wrong).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
    let wrong_digest = ArtifactRef {
        digest: artifact_digest(b"xyz"),
        ..literal
    };
    fs::write(blob(root.path(), &wrong_digest), b"abc").unwrap();
    assert_eq!(
        store.read(&wrong_digest).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn repeated_put_keeps_verified_blob_and_stable_lock() {
    let root = tempfile::tempdir().unwrap();
    let store = FileArtifactStore::open(root.path(), 16).unwrap();
    let first = store.put(b"\0\xffraw bytes").unwrap();
    let path = blob(root.path(), &first);
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    assert_eq!(store.put(b"\0\xffraw bytes").unwrap(), first);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), modified);
    assert_eq!(fs::read(&path).unwrap(), b"\0\xffraw bytes");
    assert!(root
        .path()
        .join(format!(".{}.lock", &first.digest.as_str()[7..]))
        .is_file());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
    let reopened = FileArtifactStore::open(root.path(), 16).unwrap();
    assert_eq!(reopened.read(&first).unwrap(), b"\0\xffraw bytes");
}

#[test]
fn corruption_is_rejected_and_put_never_repairs_existing_evidence() {
    let root = tempfile::tempdir().unwrap();
    let store = FileArtifactStore::open(root.path(), 4).unwrap();
    let expected = store.put(b"abc").unwrap();
    let path = blob(root.path(), &expected);
    for corrupt in [b"xyz".as_slice(), b"ab", b"abcd", b"abcde"] {
        fs::write(&path, corrupt).unwrap();
        assert_eq!(
            store.read(&expected).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(
            store.put(b"abc").unwrap_err().kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(fs::read(&path).unwrap(), corrupt);
        assert!(!fs::read_dir(root.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .path()
                .extension()
                .is_some_and(|ext| ext == "tmp")
        }));
    }
    fs::remove_file(&path).unwrap();
    assert_eq!(
        store.read(&expected).unwrap_err().kind(),
        ErrorKind::NotFound
    );
}

#[test]
fn oversized_reference_is_rejected_before_missing_blob_lookup() {
    let root = tempfile::tempdir().unwrap();
    let store = FileArtifactStore::open(root.path(), 3).unwrap();
    for byte_len in [4, u64::MAX] {
        let oversized = ArtifactRef {
            byte_len,
            ..reference(b"abc")
        };
        assert_eq!(
            store.read(&oversized).unwrap_err().kind(),
            ErrorKind::InvalidInput
        );
    }
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn per_digest_lock_prevents_cooperative_publication() {
    let root = tempfile::tempdir().unwrap();
    let store = FileArtifactStore::open(root.path(), 8).unwrap();
    let expected = reference(b"abc");
    let path = root
        .path()
        .join(format!(".{}.lock", &expected.digest.as_str()[7..]));
    let held = ghost_storage::StableLock::try_acquire(&path).unwrap();
    assert_eq!(store.put(b"abc").unwrap_err().kind(), ErrorKind::WouldBlock);
    assert!(!blob(root.path(), &expected).exists());
    drop(held);
    assert_eq!(store.put(b"abc").unwrap(), expected);
}

#[test]
fn evidence_wire_types_round_trip_and_reject_unknown_fields() {
    let artifacts = TrialArtifacts {
        stdout: reference(b"stdout"),
        stderr: reference(b""),
        output: Some(reference(b"output")),
    };
    let value = serde_json::to_value(&artifacts).unwrap();
    assert_eq!(
        serde_json::from_value::<TrialArtifacts>(value.clone()).unwrap(),
        artifacts
    );
    let mut unknown = value.clone();
    unknown["extra"] = true.into();
    assert!(serde_json::from_value::<TrialArtifacts>(unknown).is_err());
    let mut unknown_ref = value["stdout"].clone();
    unknown_ref["path"] = "elsewhere".into();
    assert!(serde_json::from_value::<ArtifactRef>(unknown_ref).is_err());
    let mut no_output = value;
    no_output["output"] = serde_json::Value::Null;
    assert!(serde_json::from_value::<TrialArtifacts>(no_output)
        .unwrap()
        .output
        .is_none());
}

#[cfg(unix)]
fn link_dir(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[cfg(windows)]
fn link_dir(target: &Path, link: &Path) {
    let output = std::process::Command::new("cmd")
        .args(["/D", "/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .expect("directory junction fixture must be created, not skipped");
    assert!(
        output.status.success(),
        "junction fixture failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn linked_root_and_ancestor_are_rejected_before_creating_children() {
    let base = tempfile::tempdir().unwrap();
    let real = base.path().join("real");
    fs::create_dir(&real).unwrap();
    let linked = base.path().join("linked");
    link_dir(&real, &linked);
    assert!(FileArtifactStore::open(&linked, 8).is_err());
    assert!(FileArtifactStore::open(linked.join("child"), 8).is_err());
    assert!(!real.join("child").exists());
}

#[test]
fn root_and_ancestors_are_revalidated_after_open() {
    for replace_ancestor in [false, true] {
        let base = tempfile::tempdir().unwrap();
        let parent = base.path().join("parent");
        let root = parent.join("root");
        let store = FileArtifactStore::open(&root, 8).unwrap();
        let expected = store.put(b"abc").unwrap();
        let replaced = if replace_ancestor { &parent } else { &root };
        let moved = base.path().join("moved");
        fs::rename(replaced, &moved).unwrap();
        link_dir(&moved, replaced);
        assert!(store.read(&expected).is_err());
        assert!(store.put(b"abc").is_err());
    }
}

#[test]
fn linked_record_is_rejected_without_following_or_overwriting_it() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("root");
    let target = base.path().join("target");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("sentinel"), b"unchanged").unwrap();
    let store = FileArtifactStore::open(&root, 8).unwrap();
    let expected = reference(b"abc");
    let path = blob(&root, &expected);
    link_dir(&target, &path);
    assert!(store.read(&expected).is_err());
    assert!(store.put(b"abc").is_err());
    assert_eq!(fs::read(target.join("sentinel")).unwrap(), b"unchanged");
    assert!(
        fs::symlink_metadata(&path).unwrap().is_dir()
            || fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
    );
}

#[test]
fn linked_lock_is_rejected() {
    let base = tempfile::tempdir().unwrap();
    let target = base.path().join("target");
    fs::create_dir(&target).unwrap();
    let root = base.path().join("root");
    let store = FileArtifactStore::open(&root, 8).unwrap();
    let expected = reference(b"abc");
    link_dir(
        &target,
        &root.join(format!(".{}.lock", &expected.digest.as_str()[7..])),
    );
    assert!(store.put(b"abc").is_err());
    assert!(!blob(&root, &expected).exists());
}

#[cfg(unix)]
#[test]
fn file_symlink_record_is_rejected_and_target_is_preserved() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("root");
    let store = FileArtifactStore::open(&root, 8).unwrap();
    let expected = reference(b"abc");
    let target = base.path().join("target");
    fs::write(&target, b"abc").unwrap();
    std::os::unix::fs::symlink(&target, blob(&root, &expected)).unwrap();
    assert!(store.read(&expected).is_err());
    assert!(store.put(b"abc").is_err());
    assert_eq!(fs::read(&target).unwrap(), b"abc");
}
