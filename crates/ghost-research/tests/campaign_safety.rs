mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection, Purpose};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;

fn reference() -> ArtifactRef {
    ArtifactRef {
        digest: artifact_digest(b"x"),
        byte_len: 1,
    }
}
fn reserved() -> CampaignProjection {
    let mut ledger = CampaignProjection::default();
    let plan = support::plan();
    ledger
        .apply(
            &plan,
            &CampaignEvent::Configure {
                manifest: reference(),
                started_ms: 100,
                evidence_limit: 100_000,
                bundle_bytes: 1,
            },
        )
        .unwrap();
    ledger
        .apply(
            &plan,
            &CampaignEvent::Reserve {
                attempt_id: "baseline".into(),
                candidate_digest: plan.baseline_digest.clone(),
                purpose: Purpose::Baseline,
                now_ms: 101,
                bytes: 4096,
            },
        )
        .unwrap();
    ledger
}
fn wire(value: serde_json::Value) -> CampaignEvent {
    serde_json::from_value(value).unwrap()
}
#[test]
fn cleanup_uncertainty_blocks_further_dispatch_and_cannot_be_success() {
    let plan = support::plan();
    let mut ledger = reserved();
    ledger.apply(&plan,&wire(serde_json::json!({"kind":"launch_intent","attempt_id":"baseline","nonce":"frozen-nonce","now_ms":102}))).unwrap();
    ledger.apply(&plan,&wire(serde_json::json!({"kind":"observed","attempt_id":"baseline","successful":false,"unknown_effect":true,"now_ms":103,"elapsed_ms":1,"artifacts":[reference()]}))).unwrap();
    assert!(ledger.attempts["baseline"].unknown_effect);
    assert!(ledger
        .apply(
            &plan,
            &CampaignEvent::Reserve {
                attempt_id: "next".into(),
                candidate_digest: plan.baseline_digest.clone(),
                purpose: Purpose::Reproduction,
                now_ms: 104,
                bytes: 4096
            }
        )
        .is_err());
}
#[test]
fn absolute_deadline_is_rechecked_at_launch_and_success_admission() {
    let plan = support::plan();
    let mut ledger = reserved();
    assert!(ledger.apply(&plan,&wire(serde_json::json!({"kind":"launch_intent","attempt_id":"baseline","nonce":"frozen-nonce","now_ms":10_100}))).is_err());
    ledger.apply(&plan,&wire(serde_json::json!({"kind":"launch_intent","attempt_id":"baseline","nonce":"frozen-nonce","now_ms":102}))).unwrap();
    assert!(ledger.apply(&plan,&wire(serde_json::json!({"kind":"observed","attempt_id":"baseline","successful":true,"unknown_effect":false,"now_ms":10_100,"elapsed_ms":1,"artifacts":[reference()]}))).is_err());
    assert!(!ledger.attempts["baseline"].observed);
}
#[test]
fn unknown_cleanup_is_never_an_admissible_success() {
    let plan = support::plan();
    let mut ledger = reserved();
    ledger.apply(&plan,&wire(serde_json::json!({"kind":"launch_intent","attempt_id":"baseline","nonce":"frozen-nonce","now_ms":102}))).unwrap();
    assert!(ledger.apply(&plan,&wire(serde_json::json!({"kind":"observed","attempt_id":"baseline","successful":true,"unknown_effect":true,"now_ms":103,"elapsed_ms":1,"artifacts":[reference()]}))).is_err());
}
