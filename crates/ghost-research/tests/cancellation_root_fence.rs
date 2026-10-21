mod support;
use ghost_research::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use ghost_research::campaign::{CampaignEvent, Purpose};
use ghost_research::ports::ArtifactStore;
use ghost_research::state::StudyEvent;
#[test]
fn finalized_cancellation_unblocks_new_work_only_when_effects_are_known_settled() {
    for unknown in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let artifacts = FileArtifactStore::open(dir.path().join("artifacts"), 4096).unwrap();
        let reference = artifacts.put(b"{}").unwrap();
        let store = FileStudyStore::open(dir.path(), 1_000_000).unwrap();
        let mut state = store
            .create_configured(
                support::plan(),
                CampaignEvent::Configure {
                    manifest: reference.clone(),
                    started_ms: 100,
                    evidence_limit: 100_000,
                    bundle_bytes: 2,
                },
            )
            .unwrap();
        let owner = store.try_own("study-1").unwrap();
        state = store
            .apply(&owner, state.revision(), StudyEvent::Begin)
            .unwrap();
        for event in [
            CampaignEvent::Reserve {
                attempt_id: "baseline".into(),
                candidate_digest: support::plan().baseline_digest,
                purpose: Purpose::Baseline,
                now_ms: 101,
                bytes: 4096,
            },
            CampaignEvent::LaunchIntent {
                attempt_id: "baseline".into(),
                nonce: "birth".into(),
                now_ms: 102,
            },
        ] {
            state = store
                .apply(&owner, state.revision(), StudyEvent::Campaign { event })
                .unwrap();
        }
        state = store.request_cancel("study-1", state.revision()).unwrap();
        state = store
            .apply(
                &owner,
                state.revision(),
                StudyEvent::Campaign {
                    event: CampaignEvent::Observed {
                        attempt_id: "baseline".into(),
                        successful: false,
                        unknown_effect: unknown,
                        now_ms: 103,
                        elapsed_ms: 1,
                        artifacts: vec![reference.clone()],
                    },
                },
            )
            .unwrap();
        let before = std::fs::read(dir.path().join("study-1.json")).unwrap();
        let mut missing = reference.clone();
        missing.digest = ghost_research::identity::artifact_digest(b"missing report");
        assert!(store
            .conclude(&owner, state.revision(), missing, true)
            .is_err());
        assert_eq!(
            std::fs::read(dir.path().join("study-1.json")).unwrap(),
            before,
            "partial finalization escaped atomic publication"
        );
        store
            .conclude(&owner, state.revision(), reference, true)
            .unwrap();
        drop(owner);
        let mut next = support::plan();
        next.study_id = "next".into();
        store.create(next).unwrap();
        assert_eq!(store.try_own("next").is_ok(), !unknown);
    }
}
