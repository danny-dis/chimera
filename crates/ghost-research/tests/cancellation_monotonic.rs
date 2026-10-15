mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection, Purpose};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;
#[test]
fn requested_cancellation_only_allows_cleanup_and_report_events() {
    let plan = support::plan();
    let mut ledger = CampaignProjection::default();
    for event in [
        CampaignEvent::Configure {
            manifest: ArtifactRef {
                digest: artifact_digest(b"x"),
                byte_len: 1,
            },
            started_ms: 100,
            evidence_limit: 100_000,
            bundle_bytes: 1,
        },
        CampaignEvent::Reserve {
            attempt_id: "baseline".into(),
            candidate_digest: plan.baseline_digest.clone(),
            purpose: Purpose::Baseline,
            now_ms: 101,
            bytes: 4096,
        },
        CampaignEvent::CancelRequested {},
    ] {
        ledger.apply(&plan, &event).unwrap();
    }
    for forbidden in [
        CampaignEvent::CancelRequested {},
        CampaignEvent::Interrupted {
            attempt_id: "baseline".into(),
        },
    ] {
        assert!(
            ledger.apply(&plan, &forbidden).is_err(),
            "cancellation metadata reservation can be consumed by repeated control events"
        );
    }
}
