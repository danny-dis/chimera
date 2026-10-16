mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection, Purpose};
use ghost_research::contracts::{Digest, StudyPlan};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;
use serde_json::json;
fn decode(value: serde_json::Value) -> CampaignEvent {
    serde_json::from_value(value).expect("versioned schedule event must be supported")
}
fn reference() -> ArtifactRef {
    ArtifactRef {
        digest: artifact_digest(b"evidence"),
        byte_len: 8,
    }
}
fn setup() -> (StudyPlan, CampaignProjection) {
    let plan = support::plan();
    let mut cx = CampaignProjection::default();
    cx.apply(&plan, &decode(json!({"kind":"configure_scheduled", "manifest":reference(), "started_ms":100,"evidence_limit":4294967296u64,"bundle_bytes":100,"confirmation_dataset":null}))).unwrap();
    let baseline = plan.baseline_digest.clone();
    let mut first = serde_json::to_value(reserve(
        &baseline,
        "baseline",
        "baseline",
        &plan.benchmark_digest,
    ))
    .unwrap();
    first["now_ms"] = json!(101);
    cx.apply(&plan, &decode(first)).unwrap();
    cx.apply(
        &plan,
        &CampaignEvent::LaunchIntent {
            attempt_id: "baseline".into(),
            nonce: "owned".into(),
            now_ms: 102,
        },
    )
    .unwrap();
    cx.apply(
        &plan,
        &CampaignEvent::Observed {
            attempt_id: "baseline".into(),
            successful: true,
            unknown_effect: false,
            now_ms: 103,
            elapsed_ms: 1,
            artifacts: vec![reference()],
        },
    )
    .unwrap();
    (plan, cx)
}
fn reserve(digest: &Digest, id: &str, purpose: &str, dataset: &Digest) -> CampaignEvent {
    decode(
        json!({"kind":"reserve_scheduled","attempt_id":id,"candidate_digest":digest,"purpose":purpose,"now_ms":104,"bytes":ghost_research::campaign::disk::TRIAL_CAPACITY,"dataset_digest":dataset}),
    )
}
fn freeze(plan: &StudyPlan) -> CampaignEvent {
    decode(
        json!({"kind":"freeze_schedule","schedule":{"finalist_digest":plan.baseline_digest,"confirmation_session":null}}),
    )
}
#[test]
fn versioned_campaign_requires_frozen_reproduction_schedule() {
    let (plan, mut cx) = setup();
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &plan.baseline_digest,
                "reproduction",
                "reproduction",
                &plan.benchmark_digest
            )
        )
        .is_err());
    cx.apply(&plan, &freeze(&plan)).unwrap();
    cx.apply(
        &plan,
        &reserve(
            &plan.baseline_digest,
            "reproduction",
            "reproduction",
            &plan.benchmark_digest,
        ),
    )
    .unwrap();
}
#[test]
fn legacy_reservation_cannot_bypass_versioned_schedule() {
    let (plan, mut cx) = setup();
    cx.apply(&plan, &freeze(&plan)).unwrap();
    assert!(cx
        .apply(
            &plan,
            &CampaignEvent::Reserve {
                attempt_id: "reproduction".into(),
                candidate_digest: plan.baseline_digest.clone(),
                purpose: Purpose::Reproduction,
                now_ms: 104,
                bytes: 4096
            }
        )
        .is_err());
}
#[test]
fn arbitrary_reproduction_digest_is_rejected() {
    let (plan, mut cx) = setup();
    cx.apply(&plan, &freeze(&plan)).unwrap();
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &artifact_digest(b"arbitrary"),
                "reproduction",
                "reproduction",
                &plan.benchmark_digest
            )
        )
        .is_err());
}
#[test]
fn confirmation_without_configured_dataset_is_rejected() {
    let (plan, mut cx) = setup();
    cx.apply(&plan, &freeze(&plan)).unwrap();
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &plan.baseline_digest,
                "confirmation-baseline",
                "confirmation_baseline",
                &plan.benchmark_digest
            )
        )
        .is_err());
}
#[test]
fn wrong_dataset_and_repeated_schedule_are_rejected() {
    let (plan, mut cx) = setup();
    cx.apply(&plan, &freeze(&plan)).unwrap();
    assert!(cx
        .apply(
            &plan,
            &reserve(
                &plan.baseline_digest,
                "reproduction",
                "reproduction",
                &artifact_digest(b"wrong split")
            )
        )
        .is_err());
    assert!(cx.apply(&plan, &freeze(&plan)).is_err());
}
#[test]
fn unobserved_finalist_cannot_be_frozen() {
    let (plan, mut cx) = setup();
    assert!(cx.apply(&plan,&decode(json!({"kind":"freeze_schedule","schedule":{"finalist_digest":artifact_digest(b"never observed"),"confirmation_session":null}}))).is_err());
}
