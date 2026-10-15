mod support;
use ghost_research::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use ghost_research::campaign::{CampaignEvent, Purpose};
use ghost_research::ports::ArtifactStore;
use ghost_research::program;
use ghost_research::state::StudyEvent;

#[test]
fn historical_completed_records_remain_readable_exportable_and_do_not_block_new_studies() {
    for reserved_trial in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let artifacts = FileArtifactStore::open(dir.path().join("artifacts"), 4096).unwrap();
        let manifest = artifacts.put(b"x").unwrap();
        let report = artifacts
            .put(br#"{"finding":{"decision":"defer","adoption_eligible":false}}"#)
            .unwrap();
        let plan = support::plan();
        let mut events = vec![
            StudyEvent::Campaign {
                event: CampaignEvent::LegacyConfigure {
                    manifest,
                    started_ms: 100,
                    evidence_limit: 10_000,
                    bundle_bytes: if reserved_trial { 1 } else { 6_000 },
                },
            },
            StudyEvent::Begin,
        ];
        if reserved_trial {
            events.extend([
                StudyEvent::Campaign {
                    event: CampaignEvent::Reserve {
                        attempt_id: "baseline".into(),
                        candidate_digest: plan.baseline_digest.clone(),
                        purpose: Purpose::Baseline,
                        now_ms: 101,
                        bytes: 6_000,
                    },
                },
                StudyEvent::Campaign {
                    event: CampaignEvent::LaunchIntent {
                        attempt_id: "baseline".into(),
                        nonce: "historical".into(),
                        now_ms: 102,
                    },
                },
                StudyEvent::Campaign {
                    event: CampaignEvent::Observed {
                        attempt_id: "baseline".into(),
                        successful: false,
                        unknown_effect: false,
                        now_ms: 103,
                        elapsed_ms: 1,
                        artifacts: vec![report.clone()],
                    },
                },
            ]);
        }
        events.push(StudyEvent::Campaign {
            event: CampaignEvent::Conclude { report },
        });
        let bytes = serde_json::to_vec(
            &serde_json::json!({"schema_version":1,"plan":plan,"events":events}),
        )
        .unwrap();
        std::fs::write(dir.path().join("study-1.json"), bytes).unwrap();
        let store = FileStudyStore::open(dir.path(), program::SNAPSHOT_BYTES).unwrap();
        store
            .load("study-1")
            .expect("previously valid evidence became unreadable");
        let status = program::status(dir.path(), "study-1").unwrap();
        assert_eq!(status["status"], "completed");
        assert_eq!(status["report"]["finding"]["adoption_eligible"], false);
        program::export(dir.path(), "study-1", &dir.path().join("export")).unwrap();
        let mut next = support::plan();
        next.study_id = "new".into();
        store.create(next).unwrap();
        store
            .try_own("new")
            .expect("completed legacy evidence blocked unrelated work");
    }
}
