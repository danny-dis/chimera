use ghost_ree::workflows::{validate_derived_file, Workflow};
use serde_json::{json, Value};
fn envelope() -> Value {
    json!({"evidence_id":format!("ev_{}","a".repeat(64)),"operation":"trace_application_feature","predicate_type":"rea.application-feature-trace","provider":{"id":"rea-javascript-application-workflow","name":"Synthetic test","version":"1"},"subject":null,"confidence":"derived","authority":"analyst-inference","analysis_profile":null,"raw_result":null,"parameters":{},"environment":null,"locations":[],"evidence_links":[format!("ev_{}","b".repeat(64))],"limitations":["Synthetic selected-envelope test, not live provider qualification"],"normalized_result":{"trace_id":format!("jatr_{}","c".repeat(64)),"source_evidence_id":format!("ev_{}","b".repeat(64)),"source_graph_id":format!("jag_{}","d".repeat(64)),"seed":{"kind":"string","value":"none"},"direction":"both","seed_matches":[],"graph":null,"paths":[],"native_handoffs":[],"summary":{"matched_seeds":0,"traced_nodes":0,"traced_edges":0,"terminal_paths":0,"native_handoffs":0,"observed_facts":0,"inferred_facts":0,"unknown_facts":0,"unavailable_facts":0},"coverage":{"status":"no-match","source_graph_status":"complete","total_seed_matches":0},"evidence_links":[format!("ev_{}","b".repeat(64))],"limitations":[]}})
}
fn check(bytes: &[u8]) -> anyhow::Result<Value> {
    check_kind(bytes, Workflow::TraceFeature)
}
fn check_kind(bytes: &[u8], kind: Workflow) -> anyhow::Result<Value> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("out.json");
    std::fs::write(&file, bytes)?;
    validate_derived_file(&file, kind, &[format!("ev_{}", "b".repeat(64))], 1048576)
}
#[test]
fn required_selected_envelope_fields_and_string_limitations_enforced() {
    let valid = envelope();
    assert!(check(&serde_json::to_vec(&valid).unwrap()).is_ok());
    for field in [
        "provider",
        "predicate_type",
        "subject",
        "confidence",
        "authority",
        "parameters",
        "environment",
        "locations",
        "evidence_links",
    ] {
        let mut v = valid.clone();
        v.as_object_mut().unwrap().remove(field);
        assert!(
            check(&serde_json::to_vec(&v).unwrap()).is_err(),
            "missing {field}"
        );
    }
    let mut v = valid.clone();
    v["limitations"] = json!([123]);
    assert!(check(&serde_json::to_vec(&v).unwrap()).is_err());
    let mut v = valid.clone();
    v["predicate_type"] = json!("wrong");
    assert!(check(&serde_json::to_vec(&v).unwrap()).is_err());
    let mut v = valid;
    v["normalized_result"] = json!({});
    assert!(check(&serde_json::to_vec(&v).unwrap()).is_err());
}
#[test]
fn semantic_success_requires_typed_summary_and_coverage() {
    let mut v = envelope();
    v["operation"] = json!("trace_javascript_semantics");
    v["predicate_type"] = json!("rea.javascript-semantic-trace");
    v["normalized_result"]
        .as_object_mut()
        .unwrap()
        .remove("summary");
    v["normalized_result"]["coverage"] = json!({});
    assert!(check_kind(&serde_json::to_vec(&v).unwrap(), Workflow::TraceSemantics).is_err());
}
#[test]
fn view_parent_digest_must_match_parent_identity() {
    let mut v = envelope();
    v["operation"] = json!("inspect_analysis_view");
    v["predicate_type"] = json!("rea.analysis-view");
    v["normalized_result"] = json!({"parent_evidence_id":format!("ev_{}", "b".repeat(64)),"parent_digest":"e".repeat(64),"view":{"kind":"summary"},"view_digest":"c".repeat(64),"coverage":{}});
    assert!(check_kind(&serde_json::to_vec(&v).unwrap(), Workflow::View).is_err());
}
#[test]
fn projection_does_not_retain_raw_result_or_trace_graphs() {
    let mut v = envelope();
    v["raw_result"] = json!({"large":[1,2,3]});
    v["normalized_result"]["graph"] = json!({"nodes":[1,2,3]});
    let bytes = serde_json::to_vec(&v).unwrap();
    let selected = check(&bytes).unwrap();
    assert!(selected["raw_result"].is_null());
    assert!(selected["normalized_result"].get("graph").is_none());
    assert!(selected["normalized_result"].get("paths").is_none());
}
#[test]
fn feature_counters_are_nonnegative_integers() {
    let mut v = envelope();
    v["normalized_result"]["summary"]["matched_seeds"] = json!(-1);
    assert!(check(&serde_json::to_vec(&v).unwrap()).is_err());
}
#[test]
fn invalid_parent_cardinality_is_an_error_not_a_panic() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("out.json");
    std::fs::write(&file, serde_json::to_vec(&envelope()).unwrap()).unwrap();
    for kind in [
        Workflow::TraceFeature,
        Workflow::TraceSemantics,
        Workflow::View,
        Workflow::CompareVersions,
        Workflow::CompareExportShapes,
    ] {
        assert!(validate_derived_file(&file, kind, &[], 1048576).is_err());
    }
}
#[test]
fn duplicate_selected_keys_trailing_data_and_wrong_parent_are_rejected() {
    let raw = serde_json::to_string(&envelope()).unwrap();
    let duplicate = raw.replacen(
        "\"operation\":",
        "\"operation\":\"wrong\",\"operation\":",
        1,
    );
    assert!(check(duplicate.as_bytes()).is_err());
    assert!(check(format!("{raw} {{}}").as_bytes()).is_err());
    let mut v = envelope();
    v["normalized_result"]["source_evidence_id"] = json!(format!("ev_{}", "e".repeat(64)));
    assert!(check(&serde_json::to_vec(&v).unwrap()).is_err());
}

fn view_envelope() -> Value {
    let mut v = envelope();
    v["operation"] = json!("inspect_analysis_view");
    v["predicate_type"] = json!("rea.analysis-view");
    v["normalized_result"] = json!({"kind":"page", "parent_operation":"analyze_javascript_application",
        "parent_evidence_id":format!("ev_{}", "b".repeat(64)), "parent_digest":"b".repeat(64),
        "view_digest":"c".repeat(64), "artifact":{"path":"app","sha256":"d".repeat(64)},
        "view":{"kind":"page","collection":"modules","offset":0,"limit":2},
        "items":[{},{}], "coverage":{"status":"page","examined":2,"total":3,"next_offset":2,"exhausted":false},
        "limitations":[], "unknowns":[]});
    v
}

#[test]
fn view_coverage_is_typed_and_consistent_with_the_returned_page() {
    let valid = view_envelope();
    assert!(check_kind(&serde_json::to_vec(&valid).unwrap(), Workflow::View).is_ok());
    for coverage in [
        json!({}),
        json!({"status":"page","examined":-1,"total":3,"next_offset":2,"exhausted":false}),
        json!({"status":"page","examined":2,"total":3,"next_offset":null,"exhausted":false}),
        json!({"status":"page","examined":2,"total":3,"next_offset":2,"exhausted":true}),
        json!({"status":"empty","examined":2,"total":3,"next_offset":2,"exhausted":false}),
        json!({"status":"page","examined":1,"total":3,"next_offset":1,"exhausted":false}),
    ] {
        let mut v = valid.clone();
        v["normalized_result"]["coverage"] = coverage.clone();
        assert!(
            check_kind(&serde_json::to_vec(&v).unwrap(), Workflow::View).is_err(),
            "accepted {coverage}"
        );
    }
    let mut past_end = valid;
    past_end["normalized_result"]["view"]["offset"] = json!(20);
    past_end["normalized_result"]["items"] = json!([]);
    past_end["normalized_result"]["coverage"] =
        json!({"status":"empty","examined":0,"total":3,"next_offset":null,"exhausted":true});
    assert!(check_kind(&serde_json::to_vec(&past_end).unwrap(), Workflow::View).is_ok());
}

#[test]
fn discarded_trace_collections_are_still_counted_and_shape_checked() {
    let mut v = envelope();
    v["normalized_result"]["seed_matches"] = json!([{}]);
    assert!(
        check(&serde_json::to_vec(&v).unwrap()).is_err(),
        "discarded seeds contradicted zero summary"
    );
    let mut v = envelope();
    v["normalized_result"]["paths"] = json!(0);
    assert!(
        check(&serde_json::to_vec(&v).unwrap()).is_err(),
        "a scalar is not a trace path collection"
    );
}

#[test]
fn aggregate_selected_allocation_depth_and_discarded_item_budgets_are_enforced() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("out.json");
    let parents = [format!("ev_{}", "b".repeat(64))];
    let mut v = envelope();
    v["parameters"] = json!({"many":vec!["x".repeat(600000);16]});
    std::fs::write(&path, serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(
        validate_derived_file(&path, Workflow::TraceFeature, &parents, 16 * 1024 * 1024).is_err()
    );
    let mut v = envelope();
    v["raw_result"] = json!(vec![0; 1_000_001]);
    std::fs::write(&path, serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(
        validate_derived_file(&path, Workflow::TraceFeature, &parents, 16 * 1024 * 1024).is_err()
    );
    let mut nested = Value::Null;
    for _ in 0..70 {
        nested = json!([nested]);
    }
    let mut v = envelope();
    v["raw_result"] = nested;
    std::fs::write(&path, serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(
        validate_derived_file(&path, Workflow::TraceFeature, &parents, 16 * 1024 * 1024).is_err()
    );
}
