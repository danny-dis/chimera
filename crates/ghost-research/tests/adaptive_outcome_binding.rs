mod support;
use ghost_research::campaign::{CampaignEvent, CampaignProjection};
use ghost_research::identity::artifact_digest;
use serde_json::{json, Value};

fn event(value: Value) -> CampaignEvent {
    serde_json::from_value(value).unwrap()
}
fn plan() -> ghost_research::contracts::StudyPlan {
    let mut plan = support::plan();
    plan.budgets.max_trials = 8;
    plan.budgets.max_trial_time_ms = 2_000;
    plan
}
fn reference() -> Value {
    json!({"digest":artifact_digest(b"unbound evidence"),"byte_len":16})
}
fn apply(cx: &mut CampaignProjection, value: Value) {
    cx.apply(&plan(), &event(value)).unwrap();
}
fn launched_proposal() -> CampaignProjection {
    let mut cx = CampaignProjection::default();
    apply(
        &mut cx,
        json!({"kind":"configure_adaptive","adapter_digest":artifact_digest(b"adapter"),"manifest":reference(),"started_ms":1,"evidence_limit":4_000_000_000u64,"bundle_bytes":1024,"confirmation_dataset":null,"policy":{"schema_version":1,"endpoint":"http://127.0.0.1:11434/v1/chat/completions","model":"fixture","max_proposals":1,"max_proposal_time_ms":1000}}),
    );
    apply(
        &mut cx,
        json!({"kind":"reserve_scheduled","attempt_id":"baseline","candidate_digest":plan().baseline_digest,"purpose":"baseline","now_ms":2,"bytes":ghost_research::campaign::disk::TRIAL_CAPACITY,"dataset_digest":plan().benchmark_digest}),
    );
    apply(
        &mut cx,
        json!({"kind":"launch_intent","attempt_id":"baseline","nonce":"owned","now_ms":3}),
    );
    apply(
        &mut cx,
        json!({"kind":"observed","attempt_id":"baseline","successful":true,"unknown_effect":false,"now_ms":4,"elapsed_ms":1,"artifacts":[reference()]}),
    );
    apply(
        &mut cx,
        json!({"kind":"reserve_scheduled","attempt_id":"proposal-0","candidate_digest":artifact_digest(b"request"),"purpose":"proposal","now_ms":5,"bytes":ghost_research::campaign::disk::PROPOSAL_CAPACITY,"dataset_digest":plan().benchmark_digest}),
    );
    apply(
        &mut cx,
        json!({"kind":"launch_intent","attempt_id":"proposal-0","nonce":"owned","now_ms":6}),
    );
    cx
}

#[test]
fn unbound_success_cannot_authorize_an_arbitrary_candidate() {
    let mut cx = launched_proposal();
    let observed = cx.apply(&plan(), &event(json!({"kind":"observed","attempt_id":"proposal-0","successful":true,"unknown_effect":false,"now_ms":7,"elapsed_ms":1,"artifacts":[reference()]})));
    let mut config = plan().candidate_search_space.candidates[0].clone();
    config.path_weight = 7;
    let admission = cx.apply(
        &plan(),
        &event(json!({"kind":"admit_candidate","proposal_id":"proposal-0","config":config})),
    );
    assert!(
        observed.is_err() || admission.is_err(),
        "generic success with unrelated bytes authorized an arbitrary candidate"
    );
}

fn candidate_response() -> (String, ghost_research::contracts::CandidateConfig) {
    let mut config = plan().candidate_search_space.candidates[0].clone();
    config.path_weight = 7;
    let response = json!({"choices":[{"finish_reason":"stop","message":{"content":json!({"kind":"candidate","hypothesis":"Change weights","predicted_effect":"Improve recall","falsification":"No gain","config":config}).to_string()}}]}).to_string();
    (response, config)
}
fn response_event(raw: &str, elapsed: u64) -> Value {
    json!({"kind":"proposal_observed","attempt_id":"proposal-0","raw_response":raw,"now_ms":7,"elapsed_ms":elapsed,"artifacts":[{"digest":artifact_digest(raw.as_bytes()),"byte_len":raw.len()}]})
}
#[test]
fn exact_response_admits_only_the_same_configuration() {
    let mut cx = launched_proposal();
    let (raw, config) = candidate_response();
    apply(&mut cx, response_event(&raw, 1));
    let mut different = config.clone();
    different.body_weight += 1;
    assert!(cx
        .apply(
            &plan(),
            &event(json!({"kind":"admit_candidate","proposal_id":"proposal-0","config":different}))
        )
        .is_err());
    apply(
        &mut cx,
        json!({"kind":"admit_candidate","proposal_id":"proposal-0","config":config}),
    );
    assert_eq!(cx.admitted_candidates.len(), 1);
    assert!(cx.apply(&plan(), &event(response_event(&raw, 1))).is_err());
}
#[test]
fn response_digest_length_and_presence_must_match_retained_bytes() {
    let (raw, _) = candidate_response();
    for refs in [
        json!([]),
        json!([reference()]),
        json!([{"digest":artifact_digest(raw.as_bytes()),"byte_len":raw.len()+1}]),
    ] {
        let mut cx = launched_proposal();
        let mut observed = response_event(&raw, 1);
        observed["artifacts"] = refs;
        assert!(cx.apply(&plan(), &event(observed)).is_err());
        assert!(cx.proposal_outcomes.is_empty());
        assert!(!cx.attempts["proposal-0"].observed);
    }
}
#[test]
fn malformed_or_tool_response_never_settles_success() {
    for raw in [
        "{}",
        "not-json",
        r#"{"choices":[{"finish_reason":"length","message":{"content":"{}"}}]}"#,
    ] {
        let mut cx = launched_proposal();
        assert!(cx.apply(&plan(), &event(response_event(raw, 1))).is_err());
        assert!(cx.proposal_outcomes.is_empty());
    }
}
#[test]
fn stop_cannot_authorize_a_candidate_or_another_proposal() {
    let mut cx = launched_proposal();
    let raw = json!({"choices":[{"finish_reason":"stop","message":{"content":"{\"kind\":\"stop\",\"reason\":\"Finished\"}"}}]}).to_string();
    apply(&mut cx, response_event(&raw, 1));
    let (_, config) = candidate_response();
    assert!(cx
        .apply(
            &plan(),
            &event(json!({"kind":"admit_candidate","proposal_id":"proposal-0","config":config}))
        )
        .is_err());
    let reserve = event(
        json!({"kind":"reserve_scheduled","attempt_id":"proposal-1","candidate_digest":artifact_digest(b"next request"),"purpose":"proposal","now_ms":8,"bytes":ghost_research::campaign::disk::PROPOSAL_CAPACITY,"dataset_digest":plan().benchmark_digest}),
    );
    let error = cx.apply(&plan(), &reserve).unwrap_err().to_string();
    assert!(error.contains("already stopped"), "wrong refusal: {error}");
}
#[test]
fn proposal_specific_deadline_is_stricter_than_trial_deadline() {
    let mut cx = launched_proposal();
    let (raw, _) = candidate_response();
    assert!(cx
        .apply(&plan(), &event(response_event(&raw, 1001)))
        .is_err());
    assert!(cx.proposal_outcomes.is_empty());
    assert!(!cx.attempts["proposal-0"].observed);
    apply(&mut cx, response_event(&raw, 1000));
}
#[test]
fn cancellation_refuses_successful_response_without_losing_pending_effect() {
    let mut cx = launched_proposal();
    apply(&mut cx, json!({"kind":"cancel_requested"}));
    let (raw, _) = candidate_response();
    assert!(cx.apply(&plan(), &event(response_event(&raw, 1))).is_err());
    assert!(cx.attempts["proposal-0"].unknown_effect);
    assert!(cx.proposal_outcomes.is_empty());
}
