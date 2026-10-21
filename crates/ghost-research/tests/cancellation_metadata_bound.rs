use ghost_research::campaign::CampaignEvent;
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;
use ghost_research::state::StudyEvent;
#[test]
fn worst_case_cancellation_suffix_fits_reserved_metadata_bytes() {
    let reference = ArtifactRef {
        digest: artifact_digest(b"bounded metadata"),
        byte_len: u64::MAX,
    };
    let events = vec![
        StudyEvent::Campaign {
            event: CampaignEvent::CancelRequested {},
        },
        StudyEvent::Campaign {
            event: CampaignEvent::Observed {
                attempt_id: "x".repeat(64),
                successful: false,
                unknown_effect: true,
                now_ms: u64::MAX,
                elapsed_ms: u64::MAX,
                artifacts: vec![reference.clone(); 32],
            },
        },
        StudyEvent::Campaign {
            event: CampaignEvent::Conclude { report: reference },
        },
        StudyEvent::Cancel,
    ];
    assert!(serde_json::to_vec(&events).unwrap().len() <= 8192);
}
