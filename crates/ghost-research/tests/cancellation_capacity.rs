mod support;
use ghost_research::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use ghost_research::campaign::CampaignEvent;
use ghost_research::ports::ArtifactStore;
use ghost_research::state::{StudyEvent, StudySnapshot, StudyStatus};

#[test]
fn configured_admission_keeps_full_cancellation_metadata_capacity() {
    for short in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let artifacts = FileArtifactStore::open(dir.path().join("artifacts"), 4096).unwrap();
        let manifest = artifacts.put(b"x").unwrap();
        let event = CampaignEvent::Configure {
            manifest,
            started_ms: 100,
            evidence_limit: 100_000,
            bundle_bytes: 1,
        };
        let snapshot = StudySnapshot::new(support::plan())
            .unwrap()
            .apply(StudyEvent::Campaign {
                event: event.clone(),
            })
            .unwrap();
        let limit = serde_json::to_vec(&snapshot).unwrap().len() + 8192 - usize::from(short);
        let store = FileStudyStore::open(dir.path(), limit).unwrap();
        let created = store.create_configured(support::plan(), event);
        if short {
            assert!(
                created.is_err(),
                "admission spent cancellation metadata capacity"
            );
            assert!(!dir.path().join("study-1.json").exists());
        } else {
            let created = created.unwrap();
            let owner = store.try_own("study-1").unwrap();
            assert!(store
                .apply(&owner, created.revision(), StudyEvent::Begin)
                .is_err());
            let requested = store.request_cancel("study-1", created.revision()).unwrap();
            let report = artifacts.put(b"{}").unwrap();
            let done = store
                .conclude(&owner, requested.revision(), report, true)
                .unwrap();
            assert_eq!(done.status(), StudyStatus::Cancelled);
            assert_eq!(store.load("study-1").unwrap(), done);
        }
    }
}
