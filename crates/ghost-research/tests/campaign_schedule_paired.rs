mod support;
use ghost_research::campaign::{
    disk::TRIAL_CAPACITY, CampaignEvent, CampaignProjection, FinalSchedule, Purpose,
};
use ghost_research::confirmation_registry::{
    AccessPhase, CandidateRole, FrozenSession, ScheduledAccess,
};
use ghost_research::contracts::{Digest, StudyPlan};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;

fn reference() -> ArtifactRef {
    ArtifactRef {
        digest: artifact_digest(b"evidence"),
        byte_len: 8,
    }
}
fn reserve(
    cx: &CampaignProjection,
    id: &str,
    purpose: Purpose,
    candidate: &Digest,
    dataset: &Digest,
) -> CampaignEvent {
    CampaignEvent::ReserveScheduled {
        attempt_id: id.into(),
        purpose,
        candidate_digest: candidate.clone(),
        dataset_digest: dataset.clone(),
        now_ms: cx.last_ms + 1,
        bytes: TRIAL_CAPACITY,
    }
}
fn settle(plan: &StudyPlan, cx: &mut CampaignProjection, id: &str, success: bool) {
    cx.apply(
        plan,
        &CampaignEvent::LaunchIntent {
            attempt_id: id.into(),
            nonce: "owned".into(),
            now_ms: cx.last_ms + 1,
        },
    )
    .unwrap();
    cx.apply(
        plan,
        &CampaignEvent::Observed {
            attempt_id: id.into(),
            successful: success,
            unknown_effect: false,
            now_ms: cx.last_ms + 1,
            elapsed_ms: 1,
            artifacts: vec![reference()],
        },
    )
    .unwrap();
}
fn paired() -> (StudyPlan, CampaignProjection, FinalSchedule, Digest) {
    let mut plan = support::plan();
    plan.budgets.max_trials = 8;
    let confirmation = artifact_digest(b"confirmation dataset");
    let finalist =
        artifact_digest(&serde_json::to_vec(&plan.candidate_search_space.candidates[0]).unwrap());
    let mut cx = CampaignProjection::default();
    cx.apply(
        &plan,
        &CampaignEvent::ConfigureScheduled {
            manifest: reference(),
            started_ms: 100,
            evidence_limit: 4294967296,
            bundle_bytes: 100,
            confirmation_dataset: Some(confirmation.clone()),
        },
    )
    .unwrap();
    cx.apply(
        &plan,
        &reserve(
            &cx,
            "baseline",
            Purpose::Baseline,
            &plan.baseline_digest,
            &plan.benchmark_digest,
        ),
    )
    .unwrap();
    settle(&plan, &mut cx, "baseline", true);
    cx.apply(
        &plan,
        &reserve(
            &cx,
            "candidate",
            Purpose::Selection,
            &finalist,
            &plan.benchmark_digest,
        ),
    )
    .unwrap();
    settle(&plan, &mut cx, "candidate", true);
    let session = FrozenSession {
        schema_version: 1,
        admission_digest: artifact_digest(b"admission"),
        study_id: plan.study_id.clone(),
        campaign_id: plan.study_id.clone(),
        baseline_digest: plan.baseline_digest.clone(),
        finalist_digest: finalist.clone(),
        evaluator_digest: plan.evaluator_digest.clone(),
        policy_digest: plan.policy_digest.clone(),
        schedule: vec![
            ScheduledAccess {
                attempt_id: "confirmation-baseline".into(),
                phase: AccessPhase::Confirmation,
                role: CandidateRole::Baseline,
            },
            ScheduledAccess {
                attempt_id: "confirmation-finalist".into(),
                phase: AccessPhase::Confirmation,
                role: CandidateRole::Finalist,
            },
            ScheduledAccess {
                attempt_id: "reproduction".into(),
                phase: AccessPhase::Reconstruction,
                role: CandidateRole::Finalist,
            },
        ],
    };
    (
        plan,
        cx,
        FinalSchedule {
            finalist_digest: finalist,
            confirmation_session: Some(session),
        },
        confirmation,
    )
}

#[test]
fn paired_freeze_rejects_each_altered_session_identity() {
    let (plan, cx, schedule, _) = paired();
    for field in [
        "study_id",
        "campaign_id",
        "baseline_digest",
        "finalist_digest",
        "evaluator_digest",
        "policy_digest",
    ] {
        let mut value = serde_json::to_value(&schedule).unwrap();
        value["confirmation_session"][field] = if field.ends_with("_id") {
            serde_json::json!("different")
        } else {
            serde_json::json!(artifact_digest(b"different"))
        };
        let altered = serde_json::from_value(value).unwrap();
        assert!(
            cx.clone()
                .apply(&plan, &CampaignEvent::FreezeSchedule { schedule: altered })
                .is_err(),
            "{field}"
        );
    }
}

#[test]
fn paired_freeze_rejects_swapped_roles_and_schedule_order() {
    let (plan, cx, schedule, _) = paired();
    let mut reversed = schedule.clone();
    reversed
        .confirmation_session
        .as_mut()
        .unwrap()
        .schedule
        .swap(0, 1);
    assert!(cx
        .clone()
        .apply(&plan, &CampaignEvent::FreezeSchedule { schedule: reversed })
        .is_err());
    let mut wrong_role = schedule;
    wrong_role.confirmation_session.as_mut().unwrap().schedule[0].role = CandidateRole::Finalist;
    assert!(cx
        .clone()
        .apply(
            &plan,
            &CampaignEvent::FreezeSchedule {
                schedule: wrong_role
            }
        )
        .is_err());
}

#[test]
fn paired_reservations_enforce_dataset_order_and_no_repeated_role() {
    let (plan, mut cx, schedule, dataset) = paired();
    let finalist = schedule.finalist_digest.clone();
    cx.apply(&plan, &CampaignEvent::FreezeSchedule { schedule })
        .unwrap();
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &cx,
                "confirmation-finalist",
                Purpose::ConfirmationFinalist,
                &finalist,
                &dataset
            )
        )
        .is_err());
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &cx,
                "confirmation-baseline",
                Purpose::ConfirmationBaseline,
                &plan.baseline_digest,
                &plan.benchmark_digest
            )
        )
        .is_err());
    cx.apply(
        &plan,
        &reserve(
            &cx,
            "confirmation-baseline",
            Purpose::ConfirmationBaseline,
            &plan.baseline_digest,
            &dataset,
        ),
    )
    .unwrap();
    settle(&plan, &mut cx, "confirmation-baseline", true);
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &cx,
                "different-id",
                Purpose::ConfirmationBaseline,
                &plan.baseline_digest,
                &dataset
            )
        )
        .is_err());
    cx.apply(
        &plan,
        &reserve(
            &cx,
            "confirmation-finalist",
            Purpose::ConfirmationFinalist,
            &finalist,
            &dataset,
        ),
    )
    .unwrap();
    settle(&plan, &mut cx, "confirmation-finalist", true);
    cx.apply(
        &plan,
        &reserve(
            &cx,
            "reproduction",
            Purpose::Reproduction,
            &finalist,
            &dataset,
        ),
    )
    .unwrap();
    settle(&plan, &mut cx, "reproduction", true);
    assert!(cx
        .apply(
            &plan,
            &reserve(&cx, "extra", Purpose::Reproduction, &finalist, &dataset)
        )
        .is_err());
}

#[test]
fn failed_confirmation_does_not_authorize_later_access() {
    let (plan, mut cx, schedule, dataset) = paired();
    let finalist = schedule.finalist_digest.clone();
    cx.apply(&plan, &CampaignEvent::FreezeSchedule { schedule })
        .unwrap();
    cx.apply(
        &plan,
        &reserve(
            &cx,
            "confirmation-baseline",
            Purpose::ConfirmationBaseline,
            &plan.baseline_digest,
            &dataset,
        ),
    )
    .unwrap();
    settle(&plan, &mut cx, "confirmation-baseline", false);
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &cx,
                "confirmation-finalist",
                Purpose::ConfirmationFinalist,
                &finalist,
                &dataset
            )
        )
        .is_err());
}

#[test]
fn frozen_finalist_closes_selection() {
    let (plan, mut cx, schedule, _) = paired();
    cx.apply(&plan, &CampaignEvent::FreezeSchedule { schedule })
        .unwrap();
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &cx,
                "later-selection",
                Purpose::Selection,
                &artifact_digest(b"later candidate"),
                &plan.benchmark_digest
            )
        )
        .is_err());
}
