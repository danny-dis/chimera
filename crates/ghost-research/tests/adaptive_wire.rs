use ghost_research::program::proposal_wire::{decode, Proposal};
use serde_json::{json, Value};
fn envelope(content: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({"choices":[{"finish_reason":"stop","message":{"content":content}}]}))
        .unwrap()
}
fn candidate() -> Value {
    json!({"kind":"candidate","hypothesis":"Change weights","predicted_effect":"Better recall","falsification":"No gain","config":{"case_sensitive":false,"path_weight":3,"body_weight":2,"min_match_score":1,"chunk_bytes":128,"overlap_bytes":16}})
}
#[test]
fn proposal_contract_accepts_only_bounded_explanations_and_nonexecutable_config() {
    assert!(matches!(
        decode(&envelope(&candidate().to_string())).unwrap(),
        Proposal::Candidate { .. }
    ));
    assert!(matches!(
        decode(&envelope(
            r#"{"kind":"stop","reason":"No more useful ideas"}"#
        ))
        .unwrap(),
        Proposal::Stop { .. }
    ));
    for (key, value) in [
        ("path_weight", json!(17)),
        ("body_weight", json!(-1)),
        ("case_sensitive", json!("false")),
        ("overlap_bytes", json!(128)),
        ("script", json!("evil.py")),
    ] {
        let mut message = candidate();
        message["config"][key] = value;
        assert!(
            decode(&envelope(&message.to_string())).is_err(),
            "accepted invalid config field {key}"
        );
    }
    for key in ["hypothesis", "predicted_effect", "falsification"] {
        let mut message = candidate();
        message[key] = json!(" ");
        assert!(decode(&envelope(&message.to_string())).is_err());
        message[key] = json!("x".repeat(2049));
        assert!(decode(&envelope(&message.to_string())).is_err());
    }
    let mut message = candidate();
    message["score"] = json!(1.0);
    assert!(decode(&envelope(&message.to_string())).is_err());
    assert!(decode(&envelope(
        r#"{"kind":"stop","kind":"stop","reason":"duplicate"}"#
    ))
    .is_err());
    assert!(decode(&envelope("```json\n{}\n```")).is_err());
}
#[test]
fn incomplete_error_and_tool_responses_never_become_candidates() {
    for raw in [
        json!({"error":{"message":"unavailable"}}),
        json!({"choices":[]}),
        json!({"choices":[{"finish_reason":"length","message":{"content":candidate().to_string()}}]}),
        json!({"choices":[{"finish_reason":"stop","message":{"content":candidate().to_string(),"tool_calls":[]}}]}),
    ] {
        assert!(decode(&serde_json::to_vec(&raw).unwrap()).is_err());
    }
}
