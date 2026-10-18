mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection};
use ghost_research::identity::artifact_digest;
use serde_json::{json, Value};
fn plan() -> ghost_research::contracts::StudyPlan {
    let mut plan = support::plan();
    plan.budgets.max_trials = 6;
    plan
}
fn event(value: Value) -> CampaignEvent {
    serde_json::from_value(value).expect("adaptive proposal event must be supported")
}
fn apply(cx: &mut CampaignProjection, value: Value) {
    cx.apply(&plan(), &event(value)).unwrap();
}
fn reference() -> Value {
    json!({"digest":artifact_digest(b"evidence"),"byte_len":8})
}
fn setup() -> CampaignProjection {
    let plan = support::plan();
    let mut cx = CampaignProjection::default();
    apply(
        &mut cx,
        json!({"kind":"configure_adaptive","adapter_digest":artifact_digest(b"adapter"),"manifest":reference(),"started_ms":1,"evidence_limit":4_000_000_000u64,"bundle_bytes":1024,"confirmation_dataset":null,"policy":{"schema_version":1,"endpoint":"http://127.0.0.1:11434/v1/chat/completions","model":"fixture","max_proposals":1,"max_proposal_time_ms":1000}}),
    );
    apply(
        &mut cx,
        json!({"kind":"reserve_scheduled","attempt_id":"baseline","candidate_digest":plan.baseline_digest,"purpose":"baseline","now_ms":2,"bytes":ghost_research::campaign::disk::TRIAL_CAPACITY,"dataset_digest":plan.benchmark_digest}),
    );
    apply(
        &mut cx,
        json!({"kind":"launch_intent","attempt_id":"baseline","nonce":"owned","now_ms":3}),
    );
    apply(
        &mut cx,
        json!({"kind":"observed","attempt_id":"baseline","successful":true,"unknown_effect":false,"now_ms":4,"elapsed_ms":1,"artifacts":[reference()]}),
    );
    cx
}
fn proposal() -> Value {
    json!({"kind":"reserve_scheduled","attempt_id":"proposal-0","candidate_digest":artifact_digest(b"request"),"purpose":"proposal","now_ms":5,"bytes":ghost_research::campaign::disk::TRIAL_CAPACITY,"dataset_digest":support::plan().benchmark_digest})
}
#[test]
fn candidate_outside_grid_requires_a_settled_identity_bound_proposal() {
    let mut cx = setup();
    let mut config = support::plan().candidate_search_space.candidates[0].clone();
    config.path_weight = 7;
    let digest = artifact_digest(&serde_json::to_vec(&config).unwrap());
    let reserve = event(
        json!({"kind":"reserve_scheduled","attempt_id":"candidate-0","candidate_digest":digest,"purpose":"selection","now_ms":9,"bytes":ghost_research::campaign::disk::TRIAL_CAPACITY,"dataset_digest":support::plan().benchmark_digest}),
    );
    assert!(cx.apply(&plan(), &reserve).is_err());
    let intent = serde_json::from_value::<CampaignEvent>(proposal());
    assert!(
        intent.is_ok(),
        "durable proposal purpose is missing: {intent:?}"
    );
    cx.apply(&plan(), &intent.unwrap()).unwrap();
    let admit = event(json!({"kind":"admit_candidate","proposal_id":"proposal-0","config":config}));
    assert!(cx.apply(&plan(), &admit).is_err());
    apply(
        &mut cx,
        json!({"kind":"launch_intent","attempt_id":"proposal-0","nonce":"owned","now_ms":6}),
    );
    let response = json!({"choices":[{"finish_reason":"stop","message":{"content":json!({"kind":"candidate","hypothesis":"Change weights","predicted_effect":"Improve recall","falsification":"No gain","config":config}).to_string()}}]}).to_string();
    apply(
        &mut cx,
        json!({"kind":"proposal_observed","attempt_id":"proposal-0","raw_response":response,"now_ms":7,"elapsed_ms":1,"artifacts":[{"digest":artifact_digest(response.as_bytes()),"byte_len":response.len()}]}),
    );
    cx.apply(&plan(), &admit).unwrap();
    cx.apply(&plan(), &reserve).unwrap();
}
