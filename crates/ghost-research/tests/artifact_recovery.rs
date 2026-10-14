#[path = "support/child.rs"]
mod child;
mod support;

use ghost_research::adapters::artifact_store::FileArtifactStore;
use ghost_research::adapters::file_store::FileStudyStore;
use ghost_research::evidence::TrialArtifacts;
use ghost_research::identity::artifact_digest;
use ghost_research::ports::ArtifactStore;
use ghost_research::state::StudyEvent;
use ghost_storage::{stage_record, RecordKey};
use std::path::Path;
use std::time::Duration;

const STDOUT: &[u8] = b"retained stdout\0\xff";
const STDERR: &[u8] = b"retained stderr";

fn capture(blobs: &FileArtifactStore) -> TrialArtifacts {
    TrialArtifacts {
        stdout: blobs.put(STDOUT).unwrap(),
        stderr: blobs.put(STDERR).unwrap(),
        output: None,
    }
}

fn event(artifacts: TrialArtifacts) -> StudyEvent {
    StudyEvent::RecordedWithArtifacts {
        receipt: support::receipt(&support::baseline_prepare()),
        artifacts,
    }
}

#[test]
fn child_stops_at_publication_boundary() {
    let Some(root) = std::env::var_os("GHOST_RESEARCH_ARTIFACT_CRASH_ROOT") else {
        return;
    };
    let boundary = std::env::var("GHOST_RESEARCH_ARTIFACT_CRASH_BOUNDARY").unwrap();
    let root = Path::new(&root);
    let store = FileStudyStore::open(root, 1_000_000).unwrap();
    let owner = store.try_own("study-1").unwrap();
    let blobs = FileArtifactStore::open(root.join("artifacts"), 4_096).unwrap();
    if boundary == "artifact_staged" {
        let digest = artifact_digest(STDOUT);
        let key = RecordKey::parse(&digest.as_str()[7..]).unwrap();
        let _staged = stage_record(&root.join("artifacts"), &key, STDOUT, 4_096).unwrap();
        std::process::exit(37);
    }
    let artifacts = capture(&blobs);
    match boundary.as_str() {
        "artifact_published" => (),
        "snapshot_staged" => {
            let next = store
                .load("study-1")
                .unwrap()
                .apply(event(artifacts))
                .unwrap();
            let key = RecordKey::parse("study-1").unwrap();
            let _staged =
                stage_record(root, &key, &serde_json::to_vec(&next).unwrap(), 1_000_000).unwrap();
            std::process::exit(37);
        }
        "reference_committed" => {
            store.apply(&owner, 3, event(artifacts)).unwrap();
        }
        other => panic!("unknown boundary {other}"),
    }
    // Bypass destructors and client acknowledgement, retaining exact boundary evidence.
    std::process::exit(37);
}

fn check_boundary(boundary: &str) {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    store.create(support::plan()).unwrap();
    let owner = store.try_own("study-1").unwrap();
    for (revision, event) in [
        StudyEvent::Begin,
        support::baseline_prepare(),
        support::launch("baseline-1"),
    ]
    .into_iter()
    .enumerate()
    {
        store.apply(&owner, revision as u64, event).unwrap();
    }
    let previous = store.load("study-1").unwrap();
    let reference = |bytes: &[u8]| ghost_research::evidence::ArtifactRef {
        digest: artifact_digest(bytes),
        byte_len: bytes.len() as u64,
    };
    let expected = previous
        .apply(event(TrialArtifacts {
            stdout: reference(STDOUT),
            stderr: reference(STDERR),
            output: None,
        }))
        .unwrap();
    drop(owner);
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "child_stops_at_publication_boundary",
            "--nocapture",
        ])
        .env("GHOST_RESEARCH_ARTIFACT_CRASH_ROOT", root.path())
        .env("GHOST_RESEARCH_ARTIFACT_CRASH_BOUNDARY", boundary);
    let mut child = child::OwnedChild::spawn(&mut command, Duration::from_secs(15)).unwrap();
    let (status, output) = child.finish().unwrap();
    assert_eq!(status.code(), Some(37), "boundary {boundary}: {output}");
    let reopened = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let snapshot = reopened.load("study-1").unwrap();
    let _owner = reopened.try_own("study-1").unwrap();
    if boundary == "reference_committed" {
        assert_eq!(snapshot, expected);
        assert_eq!(snapshot.revision(), 4);
        assert_eq!(&snapshot.events()[..3], previous.events());
        assert!(matches!(
            snapshot.events().last(),
            Some(StudyEvent::RecordedWithArtifacts { .. })
        ));
    } else {
        assert_eq!(snapshot, previous);
        // Unresolved launch still blocks a new trial; orphan bytes are not success.
        assert!(snapshot
            .apply(support::baseline("new-attempt", "baseline"))
            .is_err());
        assert!(snapshot.apply(StudyEvent::Finish).is_err());
    }
    let blobs = FileArtifactStore::open(root.path().join("artifacts"), 4_096).unwrap();
    if boundary == "artifact_staged" {
        let staged: Vec<_> = std::fs::read_dir(root.path().join("artifacts"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "tmp"))
            .collect();
        assert_eq!(staged.len(), 1);
        assert_eq!(std::fs::read(&staged[0]).unwrap(), STDOUT);
        assert!(blobs
            .read(&ghost_research::evidence::ArtifactRef {
                digest: artifact_digest(STDOUT),
                byte_len: STDOUT.len() as u64
            })
            .is_err());
    } else {
        for bytes in [STDOUT, STDERR] {
            let reference = ghost_research::evidence::ArtifactRef {
                digest: artifact_digest(bytes),
                byte_len: bytes.len() as u64,
            };
            assert_eq!(blobs.read(&reference).unwrap(), bytes);
        }
    }
    if boundary == "snapshot_staged" {
        let staged: Vec<_> = std::fs::read_dir(root.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "tmp"))
            .collect();
        assert_eq!(staged.len(), 1);
        let staged: ghost_research::state::StudySnapshot =
            serde_json::from_slice(&std::fs::read(&staged[0]).unwrap()).unwrap();
        assert_eq!(staged, expected);
        assert_eq!(staged.revision(), 4);
        assert_ne!(staged, snapshot);
    }
}

#[test]
fn crash_after_artifact_sync_retains_non_authoritative_staging_bytes() {
    check_boundary("artifact_staged");
}

#[test]
fn crash_after_blob_publication_keeps_orphans_and_unresolved_launch() {
    check_boundary("artifact_published");
}

#[test]
fn crash_after_snapshot_sync_keeps_previous_authority_and_staged_reference() {
    check_boundary("snapshot_staged");
}

#[test]
fn crash_after_reference_commit_before_ack_reopens_exact_committed_receipt() {
    check_boundary("reference_committed");
}
