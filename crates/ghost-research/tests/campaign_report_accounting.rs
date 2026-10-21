mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection, Purpose};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;

fn reference(bytes: &[u8]) -> ArtifactRef {
    ArtifactRef {
        digest: artifact_digest(bytes),
        byte_len: bytes.len() as u64,
    }
}
fn configure(limit: u64, bundle: u64) -> CampaignEvent {
    CampaignEvent::Configure {
        manifest: reference(b"x"),
        started_ms: 100,
        evidence_limit: limit,
        bundle_bytes: bundle,
    }
}
#[test]
fn final_report_bytes_are_charged_to_cumulative_evidence() {
    let mut ledger = CampaignProjection::default();
    let plan = support::plan();
    ledger.apply(&plan, &configure(100_000, 1)).unwrap();
    ledger
        .apply(
            &plan,
            &CampaignEvent::Conclude {
                report: reference(b"abc"),
            },
        )
        .unwrap();
    assert_eq!(
        ledger.reserved_bytes(),
        4,
        "terminal report escaped evidence accounting"
    );
}
#[test]
fn trial_reservation_cannot_spend_final_report_capacity() {
    let mut ledger = CampaignProjection::default();
    let plan = support::plan();
    ledger
        .apply(&plan, &configure(plan.budgets.max_output_bytes + 1, 1))
        .unwrap();
    let event = CampaignEvent::Reserve {
        attempt_id: "baseline".into(),
        candidate_digest: plan.baseline_digest.clone(),
        purpose: Purpose::Baseline,
        now_ms: 101,
        bytes: 1,
    };
    assert!(
        ledger.apply(&plan, &event).is_err(),
        "trial consumed final report capacity"
    );
    assert!(ledger.attempts.is_empty());
    assert_eq!(ledger.reserved_bytes(), 1);
    ledger
        .apply(
            &plan,
            &CampaignEvent::Conclude {
                report: reference(&vec![b'x'; plan.budgets.max_output_bytes as usize]),
            },
        )
        .unwrap();
    assert_eq!(ledger.reserved_bytes(), plan.budgets.max_output_bytes + 1);
}
#[test]
fn initialization_must_leave_capacity_for_a_bounded_final_report() {
    let mut ledger = CampaignProjection::default();
    let plan = support::plan();
    assert!(ledger.apply(&plan, &configure(100_000, 100_000)).is_err());
    assert!(ledger.manifest.is_none());
    assert_eq!(ledger.reserved_bytes(), 0);
}
#[test]
fn exact_report_capacity_is_accepted_but_one_byte_less_and_overflow_are_rejected() {
    let plan = support::plan();
    for (limit, bundle, accepted) in [
        (plan.budgets.max_output_bytes + 1, 1, true),
        (plan.budgets.max_output_bytes, 1, false),
        (u64::MAX, u64::MAX, false),
    ] {
        let mut ledger = CampaignProjection::default();
        assert_eq!(
            ledger.apply(&plan, &configure(limit, bundle)).is_ok(),
            accepted
        );
        if !accepted {
            assert!(ledger.manifest.is_none());
            assert_eq!(ledger.reserved_bytes(), 0);
        }
    }
}

#[test]
fn exact_trial_capacity_is_accepted_but_one_byte_over_leaves_ledger_unchanged() {
    let plan = support::plan();
    for (bytes, accepted) in [(10, true), (11, false), (u64::MAX, false)] {
        let mut ledger = CampaignProjection::default();
        ledger
            .apply(&plan, &configure(plan.budgets.max_output_bytes + 11, 1))
            .unwrap();
        let result = ledger.apply(
            &plan,
            &CampaignEvent::Reserve {
                attempt_id: "baseline".into(),
                candidate_digest: plan.baseline_digest.clone(),
                purpose: Purpose::Baseline,
                now_ms: 101,
                bytes,
            },
        );
        assert_eq!(result.is_ok(), accepted);
        assert_eq!(ledger.reserved_bytes(), if accepted { 11 } else { 1 });
        assert_eq!(ledger.attempts.len(), usize::from(accepted));
    }
}

#[test]
fn selection_preserves_both_future_verification_and_report_at_exact_capacity() {
    let plan = support::plan();
    for (spare, accepted) in [(32, true), (31, false)] {
        let mut ledger = CampaignProjection::default();
        ledger
            .apply(&plan, &configure(plan.budgets.max_output_bytes + spare, 1))
            .unwrap();
        for event in [
            CampaignEvent::Reserve {
                attempt_id: "baseline".into(),
                candidate_digest: plan.baseline_digest.clone(),
                purpose: Purpose::Baseline,
                now_ms: 101,
                bytes: 1,
            },
            CampaignEvent::LaunchIntent {
                attempt_id: "baseline".into(),
                nonce: "baseline".into(),
                now_ms: 102,
            },
            CampaignEvent::Observed {
                attempt_id: "baseline".into(),
                successful: true,
                unknown_effect: false,
                now_ms: 103,
                elapsed_ms: 1,
                artifacts: vec![reference(b"x")],
            },
        ] {
            ledger.apply(&plan, &event).unwrap();
        }
        let result = ledger.apply(
            &plan,
            &CampaignEvent::Reserve {
                attempt_id: "candidate".into(),
                candidate_digest: artifact_digest(
                    &serde_json::to_vec(&plan.candidate_search_space.candidates[0]).unwrap(),
                ),
                purpose: Purpose::Selection,
                now_ms: 104,
                bytes: 10,
            },
        );
        assert_eq!(result.is_ok(), accepted);
        assert_eq!(ledger.reserved_bytes(), if accepted { 12 } else { 2 });
        assert_eq!(ledger.attempts.len(), if accepted { 2 } else { 1 });
    }
}

#[test]
fn oversized_report_rejection_preserves_prior_evidence_and_allows_bounded_report() {
    let plan = support::plan();
    let mut ledger = CampaignProjection::default();
    ledger.apply(&plan, &configure(100_000, 1)).unwrap();
    let mut report = reference(b"x");
    report.byte_len = plan.budgets.max_output_bytes + 1;
    assert!(ledger
        .apply(&plan, &CampaignEvent::Conclude { report })
        .is_err());
    assert!(ledger.report.is_none());
    assert_eq!(ledger.reserved_bytes(), 1);
    ledger
        .apply(
            &plan,
            &CampaignEvent::Conclude {
                report: reference(b"x"),
            },
        )
        .unwrap();
    assert_eq!(ledger.reserved_bytes(), 2);
}
