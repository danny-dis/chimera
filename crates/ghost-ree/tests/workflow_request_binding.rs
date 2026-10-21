//! Synthetic protocol tests, not real-provider qualification.
use ghost_ree::workflows::{validate_derived_file_for_query, Workflow};
use serde_json::{json, Value};

fn parents() -> Vec<String> {
    vec![
        format!("ev_{}", "b".repeat(64)),
        format!("ev_{}", "c".repeat(64)),
    ]
}

fn feature() -> (Value, Value) {
    let parent = &parents()[0];
    let query = json!({"seed":{"kind":"string","value":"needle"},"direction":"both"});
    let seed = json!({"kind":"string","value":"needle","match":null,"case_sensitive":false});
    let value = json!({"evidence_id":format!("ev_{}", "a".repeat(64)),
        "operation":"trace_application_feature","predicate_type":"rea.application-feature-trace",
        "provider":{"id":"synthetic","name":"Synthetic only","version":"1"},
        "subject":null,"confidence":"inferred","authority":"analyst-inference","analysis_profile":null,
        "raw_result":null,"environment":null,"locations":[],"evidence_links":[parent],"limitations":[],
        "parameters":{"application_evidence_id":parent,"native_evidence_ids":[],"seed":seed,"direction":"both"},
        "normalized_result":{"trace_id":format!("jatr_{}", "d".repeat(64)),"source_evidence_id":parent,
            "source_graph_id":format!("jag_{}", "e".repeat(64)),"seed":seed,"direction":"both",
            "seed_matches":[],"graph":null,"paths":[],"native_handoffs":[],
            "summary":{"matched_seeds":0,"traced_nodes":0,"traced_edges":0,"terminal_paths":0,"native_handoffs":0,
                "observed_facts":0,"inferred_facts":0,"unknown_facts":0,"unavailable_facts":0},
            "coverage":{"status":"no-match","source_graph_status":"complete","total_seed_matches":0},
            "evidence_links":[parent],"limitations":[]}});
    (value, query)
}

fn check(value: &Value, kind: Workflow, query: &Value) -> anyhow::Result<Value> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("analysis.stdout");
    std::fs::write(&path, serde_json::to_vec(value)?)?;
    let ids = parents();
    let count = if matches!(
        kind,
        Workflow::CompareVersions | Workflow::CompareExportShapes
    ) {
        2
    } else {
        1
    };
    validate_derived_file_for_query(&path, kind, &ids[..count], query, 1048576)
}

#[test]
fn feature_seed_direction_and_defaults_bind_to_the_admitted_query() {
    let (value, query) = feature();
    assert!(check(&value, Workflow::TraceFeature, &query).is_ok());
    for changed in [
        json!({"seed":{"kind":"string","value":"other"},"direction":"both"}),
        json!({"seed":{"kind":"string","value":"needle"},"direction":"incoming"}),
        json!({"seed":{"kind":"string","value":"needle","case_sensitive":true},"direction":"both"}),
        json!({"seed":{"kind":"string","value":"needle","match":"exact"},"direction":"both"}),
    ] {
        assert!(
            check(&value, Workflow::TraceFeature, &changed).is_err(),
            "accepted different feature request: {changed}"
        );
    }
    let mut forged = value.clone();
    forged["normalized_result"]["seed"]["value"] = json!("other");
    assert!(check(&forged, Workflow::TraceFeature, &query).is_err());
    let mut forged = value;
    forged["parameters"]["direction"] = json!("outgoing");
    assert!(check(&forged, Workflow::TraceFeature, &query).is_err());
}

#[test]
fn semantic_filters_expected_classes_and_seed_are_request_bound() {
    let (mut value, _) = feature();
    let parent = &parents()[0];
    let query = json!({"query":{"seed":{"kind":"literal","value":"needle"},"direction":"forward-influence",
        "allowed_relations":["reads"],"expected":{"role":"sink","classes":["call-site"]}}});
    let mut canonical = query["query"].clone();
    canonical["include_ambiguous_dynamic_edges"] = json!(false);
    value["operation"] = json!("trace_javascript_semantics");
    value["predicate_type"] = json!("rea.javascript-semantic-trace");
    value["parameters"] = json!({"application_evidence_id":parent,"query":canonical});
    value["normalized_result"] = json!({"query_id":format!("jsrq_{}", "d".repeat(64)),
        "source_graph_id":format!("jsrg_{}", "e".repeat(64)),"source_evidence_id":parent,"evidence_links":[parent],
        "seed":canonical["seed"],"direction":"forward-influence","status":"no-match","seed_node_ids":[],
        "evidence_contexts":[],"nodes":[],"relations":[],"unknowns":[],"expected_match_node_ids":[],
        "summary":{"total_seed_matches":0,"traversed_nodes":0,"traversed_relations":0,"traversed_functions":0,
            "traversed_modules":0,"relevant_unknowns":0},"coverage":{"status":"complete"},"limitations":[]});
    assert!(check(&value, Workflow::TraceSemantics, &query).is_ok());
    for (pointer, changed) in [
        ("/query/seed/value", json!("other")),
        ("/query/direction", json!("callers")),
        ("/query/allowed_relations", json!(["writes"])),
        ("/query/expected/classes", json!(["function"])),
    ] {
        let mut q = query.clone();
        *q.pointer_mut(pointer).unwrap() = changed;
        assert!(
            check(&value, Workflow::TraceSemantics, &q).is_err(),
            "accepted semantic request change {pointer}"
        );
    }
    let mut forged = value;
    forged["normalized_result"]["direction"] = json!("ownership");
    assert!(check(&forged, Workflow::TraceSemantics, &query).is_err());
}

#[test]
fn selected_view_and_pagination_cannot_be_substituted() {
    let (mut value, _) = feature();
    let parent = &parents()[0];
    let query = json!({"view":{"kind":"page","collection":"modules","offset":0,"limit":2}});
    value["operation"] = json!("inspect_analysis_view");
    value["predicate_type"] = json!("rea.analysis-view");
    value["parameters"] = json!({"parent_evidence_id":parent,"view":query["view"]});
    value["normalized_result"] = json!({"kind":"page","view":query["view"],"parent_evidence_id":parent,
        "parent_operation":"analyze_javascript_application","parent_digest":"b".repeat(64),"view_digest":"d".repeat(64),
        "artifact":{"path":"app","sha256":"e".repeat(64)},"items":[{},{}],"limitations":[],"unknowns":[],
        "coverage":{"status":"page","examined":2,"total":3,"next_offset":2,"exhausted":false}});
    assert!(check(&value, Workflow::View, &query).is_ok());
    for q in [
        json!({"view":{"kind":"summary"}}),
        json!({"view":{"kind":"page","collection":"modules","offset":1,"limit":2}}),
        json!({"view":{"kind":"page","collection":"modules","offset":0,"limit":1}}),
    ] {
        assert!(check(&value, Workflow::View, &q).is_err());
    }
    let mut forged = value;
    forged["parameters"]["view"]["offset"] = json!(1);
    assert!(check(&forged, Workflow::View, &query).is_err());
}

#[test]
fn export_selectors_bind_both_parameters_and_normalized_sides() {
    let (mut value, _) = feature();
    let ids = parents();
    let query = json!({"left_module_path":"a.js","left_export_name":"read","right_module_path":"b.js","right_export_name":"read"});
    let mut params = query.clone();
    params["left_evidence_id"] = json!(ids[0]);
    params["right_evidence_id"] = json!(ids[1]);
    value["operation"] = json!("compare_javascript_export_shapes");
    value["predicate_type"] = json!("rea.javascript-export-shape-comparison");
    value["parameters"] = params;
    value["evidence_links"] = json!(ids);
    let side = |index: usize, path: &str| {
        json!({"evidence_id":ids[index],"graph_id":format!("jag_{}", "d".repeat(64)),
        "requested_module_path":path,"requested_export_name":"read","status":"selected",
        "selected_node_id":format!("jag_node_{}", "e".repeat(64)),"candidates":[],"omitted_candidates":0})
    };
    value["normalized_result"] = json!({"comparison_id":format!("jesc_{}", "d".repeat(64)),
        "left":side(0,"a.js"),"right":side(1,"b.js"),"evidence_links":ids,"limitations":[],
        "summary":{"added":0,"removed":0,"changed":0,"unknown":0},"changes":[],"property_inventories":[],
        "coverage":{"status":"complete-within-inputs","left_graph_status":"complete","right_graph_status":"complete",
            "paired_variants":0,"unpaired_left_variants":0,"unpaired_right_variants":0,"omitted_left_variants":0,
            "omitted_right_variants":0,"left_source_omitted_variants":0,"right_source_omitted_variants":0,
            "left_omitted_fields":0,"right_omitted_fields":0,"left_omitted_property_coverage":0,
            "right_omitted_property_coverage":0,"omitted_candidates":0,"omitted_changes":0}});
    assert!(check(&value, Workflow::CompareExportShapes, &query).is_ok());
    for field in [
        "left_module_path",
        "left_export_name",
        "right_module_path",
        "right_export_name",
    ] {
        let mut q = query.clone();
        q[field] = json!("other");
        assert!(
            check(&value, Workflow::CompareExportShapes, &q).is_err(),
            "accepted substituted {field}"
        );
    }
    let mut forged = value;
    forged["normalized_result"]["right"]["requested_export_name"] = json!("other");
    assert!(check(&forged, Workflow::CompareExportShapes, &query).is_err());
}

fn numeric_semantic_fixture(input: &str, echoed: &str) -> (Value, Value) {
    let (mut value, _) = feature();
    let parent = &parents()[0];
    let number: Value = serde_json::from_str(input).unwrap();
    let echo: Value = serde_json::from_str(echoed).unwrap();
    let query =
        json!({"query":{"seed":{"kind":"literal","value":number},"direction":"forward-influence"}});
    value["operation"] = json!("trace_javascript_semantics");
    value["predicate_type"] = json!("rea.javascript-semantic-trace");
    let echoed_query = json!({"seed":{"kind":"literal","value":echo},"direction":"forward-influence",
        "include_ambiguous_dynamic_edges":false,"expected":null});
    value["parameters"] = json!({"application_evidence_id":parent,"query":echoed_query});
    value["normalized_result"] = json!({"query_id":format!("jsrq_{}", "d".repeat(64)),
        "source_graph_id":format!("jsrg_{}", "e".repeat(64)),"source_evidence_id":parent,"evidence_links":[parent],
        "seed":echoed_query["seed"],"direction":"forward-influence","status":"no-match","seed_node_ids":[],
        "evidence_contexts":[],"nodes":[],"relations":[],"unknowns":[],"expected_match_node_ids":[],
        "summary":{"total_seed_matches":0,"traversed_nodes":0,"traversed_relations":0,"traversed_functions":0,
            "traversed_modules":0,"relevant_unknowns":0},"coverage":{"status":"complete"},"limitations":[]});
    (value, query)
}

#[test]
fn numeric_literals_match_exact_js_number_round_trips_without_changing_retained_bytes() {
    for (input, echo) in [
        ("1.0", "1"),
        ("-0.0", "0"),
        ("1e3", "1000"),
        ("0.25", "0.25"),
        ("9007199254740991", "9007199254740991"),
        ("9007199254740992", "9007199254740992"),
        ("9007199254740994", "9007199254740994"),
        ("1e100", "1e+100"),
    ] {
        let (value, query) = numeric_semantic_fixture(input, echo);
        assert!(
            check(&value, Workflow::TraceSemantics, &query).is_ok(),
            "lost exact numeric value {input} -> {echo}"
        );
    }
    let (value, query) = numeric_semantic_fixture("1.0", "2");
    assert!(check(&value, Workflow::TraceSemantics, &query).is_err());
}

#[test]
fn integer_literals_that_would_change_in_js_are_rejected_before_dispatch() {
    use ghost_ree::workflows::prepare_workflow;
    for input in [
        "9007199254740993",
        "-9007199254740993",
        "18446744073709551615",
        "9223372036854775807",
    ] {
        let (_, query) = numeric_semantic_fixture(input, "0");
        assert!(
            prepare_workflow(Workflow::TraceSemantics, &query, 1).is_err(),
            "admitted a lossy integer {input}"
        );
    }
}

#[test]
fn numeric_binding_preserves_provider_file_and_rejects_lossy_echo_aliases() {
    let (value, query) = numeric_semantic_fixture("1.0", "1");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("analysis.stdout");
    let bytes = serde_json::to_vec(&value).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let selected = validate_derived_file_for_query(
        &path,
        Workflow::TraceSemantics,
        &parents()[..1],
        &query,
        1048576,
    )
    .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(selected["parameters"], value["parameters"]);
    assert_eq!(
        selected["normalized_result"]["seed"],
        value["normalized_result"]["seed"]
    );
    let (value, query) = numeric_semantic_fixture("9007199254740992", "9007199254740993");
    assert!(check(&value, Workflow::TraceSemantics, &query).is_err());
}
