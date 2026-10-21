mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection, Purpose};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;
fn reference() -> ArtifactRef {
    ArtifactRef {
        digest: artifact_digest(b"manifest"),
        byte_len: 8,
    }
}
#[test]
fn reserves_reconstruction_before_exploration_and_never_refunds_unknown_spend() {
    let plan = support::plan();
    let mut ledger = CampaignProjection::default();
    ledger
        .apply(
            &plan,
            &CampaignEvent::Configure {
                manifest: reference(),
                started_ms: 100,
                evidence_limit: 100_000,
                bundle_bytes: 100,
            },
        )
        .unwrap();
    ledger
        .apply(
            &plan,
            &CampaignEvent::Reserve {
                attempt_id: "b".into(),
                candidate_digest: plan.baseline_digest.clone(),
                purpose: Purpose::Baseline,
                now_ms: 101,
                bytes: 4096,
            },
        )
        .unwrap();
    assert!(ledger
        .apply(
            &plan,
            &CampaignEvent::Reserve {
                attempt_id: "b".into(),
                candidate_digest: plan.baseline_digest.clone(),
                purpose: Purpose::Baseline,
                now_ms: 102,
                bytes: 4096
            }
        )
        .is_err());
    assert!(ledger
        .apply(
            &plan,
            &CampaignEvent::Reserve {
                attempt_id: "other".into(),
                candidate_digest: plan.baseline_digest.clone(),
                purpose: Purpose::Selection,
                now_ms: 99,
                bytes: 4096
            }
        )
        .is_err());
    assert_eq!(ledger.reserved_bytes(), 4196);
}
#[test]
fn wall_clock_regression_and_expiry_fail_closed() {
    let plan = support::plan();
    for now in [99, 10_101] {
        let mut ledger = CampaignProjection::default();
        ledger
            .apply(
                &plan,
                &CampaignEvent::Configure {
                    manifest: reference(),
                    started_ms: 100,
                    evidence_limit: 100_000,
                    bundle_bytes: 100,
                },
            )
            .unwrap();
        assert!(ledger
            .apply(
                &plan,
                &CampaignEvent::Reserve {
                    attempt_id: "b".into(),
                    candidate_digest: plan.baseline_digest.clone(),
                    purpose: Purpose::Baseline,
                    now_ms: now,
                    bytes: 4096
                }
            )
            .is_err());
    }
}
