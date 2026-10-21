mod support;

use ghost_research::adapters::artifact_store::FileArtifactStore;
use ghost_research::adapters::file_store::FileStudyStore;
use ghost_research::evidence::{ArtifactRef, TrialArtifacts};
use ghost_research::identity::artifact_digest;
use ghost_research::ports::ArtifactStore;
use ghost_research::state::{StudyEvent, StudyStatus};

fn launched(store: &FileStudyStore, owner: &ghost_research::adapters::file_store::CampaignGuard) {
    for (revision, event) in [
        StudyEvent::Begin,
        support::baseline_prepare(),
        support::launch("baseline-1"),
    ]
    .into_iter()
    .enumerate()
    {
        store.apply(owner, revision as u64, event).unwrap();
    }
}

fn evidence(blobs: &FileArtifactStore) -> TrialArtifacts {
    TrialArtifacts {
        stdout: blobs.put(b"actual stdout\0\xff").unwrap(),
        stderr: blobs.put(b"actual stderr").unwrap(),
        output: Some(blobs.put(b"output bytes, not a score claim").unwrap()),
    }
}

fn recorded(artifacts: TrialArtifacts) -> StudyEvent {
    StudyEvent::RecordedWithArtifacts {
        receipt: support::receipt(&support::baseline_prepare()),
        artifacts,
    }
}

#[test]
fn missing_artifact_cannot_commit_a_receipt_or_change_revision() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    store.create(support::plan()).unwrap();
    let owner = store.try_own("study-1").unwrap();
    launched(&store, &owner);
    let missing = ArtifactRef {
        digest: artifact_digest(b"missing"),
        byte_len: 7,
    };
    assert!(store
        .apply(
            &owner,
            3,
            recorded(TrialArtifacts {
                stdout: missing.clone(),
                stderr: missing,
                output: None,
            })
        )
        .is_err());
    assert_eq!(store.load("study-1").unwrap().revision(), 3);
}

#[test]
fn referenced_binary_bytes_survive_reopen_and_mutation_blocks_load() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    store.create(support::plan()).unwrap();
    let owner = store.try_own("study-1").unwrap();
    launched(&store, &owner);
    let blobs = FileArtifactStore::open(root.path().join("artifacts"), 4_096).unwrap();
    let captured = evidence(&blobs);
    let snapshot = store.apply(&owner, 3, recorded(captured.clone())).unwrap();
    drop(owner);
    let reopened = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    assert_eq!(reopened.load("study-1").unwrap(), snapshot);
    assert_eq!(
        blobs.read(&captured.stdout).unwrap(),
        b"actual stdout\0\xff"
    );
    let path = root
        .path()
        .join("artifacts")
        .join(format!("{}.json", &captured.stdout.digest.as_str()[7..]));
    std::fs::write(&path, b"mutated stdout").unwrap();
    let before = std::fs::read(root.path().join("study-1.json")).unwrap();
    assert!(reopened.load("study-1").is_err());
    assert!(reopened.cancel("study-1", 4).is_err());
    assert_eq!(
        std::fs::read(root.path().join("study-1.json")).unwrap(),
        before
    );
    assert_eq!(std::fs::read(path).unwrap(), b"mutated stdout");
}

#[test]
fn artifact_length_and_plan_limits_are_enforced_before_reference_commit() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    store.create(support::plan()).unwrap();
    let owner = store.try_own("study-1").unwrap();
    launched(&store, &owner);
    let blobs = FileArtifactStore::open(root.path().join("artifacts"), 8_192).unwrap();
    let mut captured = evidence(&blobs);
    captured.stdout.byte_len += 1;
    assert!(store.apply(&owner, 3, recorded(captured)).is_err());
    let large = blobs.put(&vec![b'x'; 4_097]).unwrap();
    let captured = TrialArtifacts {
        stdout: large.clone(),
        stderr: large.clone(),
        output: None,
    };
    assert!(store.apply(&owner, 3, recorded(captured)).is_err());
    assert_eq!(blobs.read(&large).unwrap().len(), 4_097);
    assert_eq!(store.load("study-1").unwrap().revision(), 3);
}

#[test]
fn cancellation_rejects_late_artifact_receipt_without_deleting_orphans() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    store.create(support::plan()).unwrap();
    let owner = store.try_own("study-1").unwrap();
    launched(&store, &owner);
    let blobs = FileArtifactStore::open(root.path().join("artifacts"), 4_096).unwrap();
    let captured = evidence(&blobs);
    let cancelled = store.cancel("study-1", 3).unwrap();
    assert!(store.apply(&owner, 4, recorded(captured.clone())).is_err());
    assert_eq!(store.load("study-1").unwrap(), cancelled);
    assert_eq!(cancelled.status(), StudyStatus::Cancelled);
    assert_eq!(blobs.read(&captured.stderr).unwrap(), b"actual stderr");
}

#[test]
fn artifact_backed_event_keeps_identity_and_wire_validation() {
    let root = tempfile::tempdir().unwrap();
    let blobs = FileArtifactStore::open(root.path(), 4_096).unwrap();
    let mut event = recorded(evidence(&blobs));
    let StudyEvent::RecordedWithArtifacts { receipt, .. } = &mut event else {
        unreachable!()
    };
    receipt.trial_id = "wrong".into();
    assert!(support::launched().apply(event).is_err());
    let mut wire = serde_json::to_value(recorded(evidence(&blobs))).unwrap();
    wire["recorded_with_artifacts"]["artifacts"]["stdout"]["extra"] = true.into();
    assert!(serde_json::from_value::<StudyEvent>(wire).is_err());
}
