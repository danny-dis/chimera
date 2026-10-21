mod support;
use ghost_research::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use ghost_research::campaign::{CampaignEvent, Purpose};
use ghost_research::ports::ArtifactStore;
use ghost_research::state::{StudyEvent, StudyStatus, MAX_EVENTS};
#[test]
fn near_event_limit_admission_retains_complete_requested_cleanup_suffix() {
    let dir = tempfile::tempdir().unwrap();
    let artifacts = FileArtifactStore::open(dir.path().join("artifacts"), 4096).unwrap();
    let reference = artifacts.put(b"x").unwrap();
    let plan = support::plan();
    let store = FileStudyStore::open(dir.path(), 16 * 1024 * 1024).unwrap();
    let created = store
        .create_configured(
            plan.clone(),
            CampaignEvent::Configure {
                manifest: reference.clone(),
                started_ms: 100,
                evidence_limit: 1_000_000,
                bundle_bytes: 1,
            },
        )
        .unwrap();
    let owner = store.try_own("study-1").unwrap();
    let mut events = created.events().to_vec();
    events.push(StudyEvent::Begin);
    for event in [
        CampaignEvent::Reserve {
            attempt_id: "baseline".into(),
            candidate_digest: plan.baseline_digest.clone(),
            purpose: Purpose::Baseline,
            now_ms: 101,
            bytes: 128,
        },
        CampaignEvent::LaunchIntent {
            attempt_id: "baseline".into(),
            nonce: "historical".into(),
            now_ms: 102,
        },
    ] {
        events.push(StudyEvent::Campaign { event });
    }
    while events.len() < MAX_EVENTS - 4 {
        events.push(StudyEvent::Campaign {
            event: CampaignEvent::Interrupted {
                attempt_id: "baseline".into(),
            },
        });
    }
    std::fs::write(
        dir.path().join("study-1.json"),
        serde_json::to_vec(&serde_json::json!({"schema_version":1,"plan":plan,"events":events}))
            .unwrap(),
    )
    .unwrap();
    let mut state = store.load("study-1").unwrap();
    let before = std::fs::read(dir.path().join("study-1.json")).unwrap();
    assert!(store
        .apply(
            &owner,
            state.revision(),
            StudyEvent::Campaign {
                event: CampaignEvent::Interrupted {
                    attempt_id: "baseline".into(),
                }
            }
        )
        .is_err());
    assert_eq!(
        before,
        std::fs::read(dir.path().join("study-1.json")).unwrap()
    );
    state = store.request_cancel("study-1", state.revision()).unwrap();
    state = store
        .apply(
            &owner,
            state.revision(),
            StudyEvent::Campaign {
                event: CampaignEvent::Observed {
                    attempt_id: "baseline".into(),
                    successful: false,
                    unknown_effect: false,
                    now_ms: 103,
                    elapsed_ms: 0,
                    artifacts: vec![reference.clone()],
                },
            },
        )
        .unwrap();
    let report = artifacts.put(b"{}").unwrap();
    let done = store
        .conclude(&owner, state.revision(), report, true)
        .unwrap();
    assert_eq!(done.status(), StudyStatus::Cancelled);
    assert_eq!(done.events().len(), MAX_EVENTS);
    assert_eq!(store.load("study-1").unwrap(), done);
}
