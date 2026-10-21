mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection};
use ghost_research::identity::artifact_digest;
use serde_json::json;

fn adaptive_event() -> serde_json::Value {
    json!({"kind":"configure_adaptive","adapter_digest":artifact_digest(b"adapter"),"manifest":{"digest":artifact_digest(b"manifest"),"byte_len":8},"started_ms":1,"evidence_limit":4_000_000_000u64,"bundle_bytes":1024,"confirmation_dataset":null,"policy":{"schema_version":1,"endpoint":"http://127.0.0.1:11434/v1/chat/completions","model":"explicit-local-model","max_proposals":1,"max_proposal_time_ms":1000}})
}
#[test]
fn adaptive_configuration_is_explicit_versioned_and_budgeted() {
    let decoded = serde_json::from_value::<CampaignEvent>(adaptive_event());
    assert!(
        decoded.is_ok(),
        "adaptive configuration event is not implemented: {decoded:?}"
    );
    let mut ledger = CampaignProjection::default();
    ledger.apply(&support::plan(), &decoded.unwrap()).unwrap();
    assert!(ledger.schedule_required);
    for (field, value) in [
        ("max_proposals", json!(0)),
        ("max_proposal_time_ms", json!(0)),
        ("schema_version", json!(2)),
        ("endpoint", json!("http://example.com/v1/chat/completions")),
    ] {
        let mut wire = adaptive_event();
        wire["policy"][field] = value;
        let invalid = serde_json::from_value::<CampaignEvent>(wire);
        assert!(
            invalid.is_err()
                || CampaignProjection::default()
                    .apply(&support::plan(), &invalid.unwrap())
                    .is_err()
        );
    }
}
