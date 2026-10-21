//! Synthetic selected-contract regressions; no provider qualification claim.
use ghost_ree::workflows::{validate_derived_file, Workflow};
use serde_json::{json, Value};

fn ids() -> Vec<String> {
    vec![
        format!("ev_{}", "b".repeat(64)),
        format!("ev_{}", "c".repeat(64)),
    ]
}
fn check(kind: Workflow, normalized: &Value) -> anyhow::Result<Value> {
    let (operation, predicate, count) = match kind {
        Workflow::TraceSemantics => (
            "trace_javascript_semantics",
            "rea.javascript-semantic-trace",
            1,
        ),
        Workflow::CompareVersions => (
            "compare_application_versions",
            "rea.application-version-comparison",
            2,
        ),
        Workflow::CompareExportShapes => (
            "compare_javascript_export_shapes",
            "rea.javascript-export-shape-comparison",
            2,
        ),
        _ => unreachable!(),
    };
    let ids = ids();
    let value = json!({"operation":operation,"predicate_type":predicate,"evidence_id":format!("ev_{}", "a".repeat(64)),
        "provider":{"id":"synthetic","name":"Synthetic only","version":"1"},"subject":null,
        "confidence":"inferred","authority":"analyst-inference","parameters":{},"analysis_profile":null,
        "environment":null,"raw_result":null,"locations":[],"limitations":[],"evidence_links":ids[..count],
        "normalized_result":normalized});
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("analysis.stdout");
    std::fs::write(&path, serde_json::to_vec(&value)?)?;
    validate_derived_file(&path, kind, &ids[..count], 1048576)
}
fn semantic() -> Value {
    json!({"query_id":format!("jsrq_{}", "d".repeat(64)),"source_graph_id":format!("jsrg_{}", "e".repeat(64)),
        "source_evidence_id":ids()[0],"evidence_links":[ids()[0]],"seed":{"kind":"literal","value":"none"},
        "direction":"forward-influence","status":"no-match","seed_node_ids":[],"evidence_contexts":[],"nodes":[],
        "relations":[],"unknowns":[],"expected_match_node_ids":[],"limitations":[],
        "summary":{"total_seed_matches":0,"traversed_nodes":0,"traversed_relations":0,"traversed_functions":0,
            "traversed_modules":0,"relevant_unknowns":0},"coverage":{"status":"complete"}})
}
fn version() -> Value {
    let ids = ids();
    json!({"comparison_id":format!("javc_{}", "d".repeat(64)),
        "left":{"evidence_id":ids[0],"graph_id":format!("jag_{}", "e".repeat(64)),"root_artifact_sha256":"f".repeat(64)},
        "right":{"evidence_id":ids[1],"graph_id":format!("jag_{}", "e".repeat(64)),"root_artifact_sha256":"f".repeat(64)},
        "summary":{"added":0,"removed":0,"changed":0,"unknown":0,"unchanged":0},
        "matching":{"exact_node_identity":0,"exact_content_digest":0,"exact_module_source_digest":0,"source_map_identity":0,
            "structural_fingerprint":0,"semantic_key":0,"ambiguous":0,"unmatched":0},"items":[],"graph":{},
        "coverage":{"status":"complete-within-inputs","left_graph_status":"complete","right_graph_status":"complete",
            "left_graph_omitted_count":0,"right_graph_omitted_count":0},"evidence_links":ids,"limitations":[]})
}
fn exports() -> Value {
    let mut n = version();
    n["comparison_id"] = json!(format!("jesc_{}", "d".repeat(64)));
    n["summary"].as_object_mut().unwrap().remove("unchanged");
    n["changes"] = json!([]);
    n["property_inventories"] = json!([]);
    for side in ["left", "right"] {
        n[side]["status"] = json!("selected");
        n[side]["requested_module_path"] = json!("a.js");
        n[side]["requested_export_name"] = json!("read");
        n[side]["selected_node_id"] = json!(format!("jag_node_{}", "f".repeat(64)));
        n[side]["candidates"] = json!([]);
        n[side]["omitted_candidates"] = json!(0);
    }
    n["coverage"] = json!({"status":"complete-within-inputs","left_graph_status":"complete","right_graph_status":"complete",
        "paired_variants":0,"unpaired_left_variants":0,"unpaired_right_variants":0,"omitted_left_variants":0,
        "omitted_right_variants":0,"left_source_omitted_variants":0,"right_source_omitted_variants":0,
        "left_omitted_fields":0,"right_omitted_fields":0,"left_omitted_property_coverage":0,
        "right_omitted_property_coverage":0,"omitted_candidates":0,"omitted_changes":0});
    n
}

#[test]
fn semantic_wrapper_requires_parent_echoes_and_collection_counts() {
    let valid = semantic();
    assert!(check(Workflow::TraceSemantics, &valid).is_ok());
    for key in ["source_evidence_id", "evidence_links"] {
        let mut n = valid.clone();
        n.as_object_mut().unwrap().remove(key);
        assert!(
            check(Workflow::TraceSemantics, &n).is_err(),
            "accepted missing semantic wrapper {key}"
        );
    }
    for collection in ["seed_node_ids", "nodes", "relations", "unknowns"] {
        let mut n = valid.clone();
        n[collection] = json!([{}]);
        assert!(
            check(Workflow::TraceSemantics, &n).is_err(),
            "accepted inconsistent {collection}"
        );
    }
}

#[test]
fn version_comparison_completeness_and_retained_item_totals_are_consistent() {
    let valid = version();
    assert!(check(Workflow::CompareVersions, &valid).is_ok());
    let mut n = valid.clone();
    n["coverage"]["status"] = json!("partial");
    assert!(
        check(Workflow::CompareVersions, &n).is_err(),
        "complete sources reported partial comparison"
    );
    let mut n = valid;
    n["summary"]["changed"] = json!(1);
    assert!(
        check(Workflow::CompareVersions, &n).is_err(),
        "summary invents a missing comparison item"
    );
}

#[test]
fn export_coverage_preserves_unknowns_and_explicit_truncation() {
    let valid = exports();
    assert!(check(Workflow::CompareExportShapes, &valid).is_ok());
    let mut n = valid.clone();
    n["changes"] = json!([{}]);
    n["summary"]["unknown"] = json!(1);
    assert!(
        check(Workflow::CompareExportShapes, &n).is_err(),
        "unknown result promoted to complete"
    );
    n["coverage"]["status"] = json!("partial");
    assert!(
        check(Workflow::CompareExportShapes, &n).is_ok(),
        "honest partial unknown must remain valid"
    );
    let mut n = valid;
    n["coverage"]["status"] = json!("partial");
    n["coverage"]["omitted_changes"] = json!(1);
    n["summary"]["changed"] = json!(1);
    assert!(
        check(Workflow::CompareExportShapes, &n).is_err(),
        "omitted changes must report truncated"
    );
    n["coverage"]["status"] = json!("truncated");
    assert!(
        check(Workflow::CompareExportShapes, &n).is_ok(),
        "explicit truncation must not become a fabricated full result"
    );
}

#[test]
fn semantic_unknowns_and_status_cannot_be_promoted_to_complete_coverage() {
    let mut n = semantic();
    n["unknowns"] = json!([{}]);
    n["summary"]["relevant_unknowns"] = json!(1);
    assert!(
        check(Workflow::TraceSemantics, &n).is_err(),
        "known unknowns marked complete"
    );
    n["status"] = json!("partial");
    n["coverage"]["status"] = json!("partial");
    assert!(check(Workflow::TraceSemantics, &n).is_ok());
    let mut n = semantic();
    n["status"] = json!("unsupported");
    assert!(
        check(Workflow::TraceSemantics, &n).is_err(),
        "unsupported marked complete"
    );
    n["coverage"]["status"] = json!("unavailable");
    assert!(check(Workflow::TraceSemantics, &n).is_ok());
    let mut n = semantic();
    n["status"] = json!("partial");
    assert!(
        check(Workflow::TraceSemantics, &n).is_err(),
        "partial marked complete"
    );
}

#[test]
fn no_expected_match_can_legitimately_have_matched_semantic_seeds() {
    let mut n = semantic();
    n["seed_node_ids"] = json!([format!("jsrg_node_{}", "f".repeat(64))]);
    n["nodes"] = json!([{}]);
    n["summary"]["total_seed_matches"] = json!(1);
    n["summary"]["traversed_nodes"] = json!(1);
    // Pinned REA assessment: no-match can mean no expected sink was reached,
    // not only that the initial seed was absent. The selected result has no
    // expected matches, and request binding checks the actual expected query.
    assert!(check(Workflow::TraceSemantics, &n).is_ok());
}

#[test]
fn semantic_unavailable_and_no_match_coverage_obey_pinned_assessment() {
    let mut n = semantic();
    n["status"] = json!("found");
    n["coverage"]["status"] = json!("unavailable");
    assert!(check(Workflow::TraceSemantics, &n).is_err());
    n["status"] = json!("no-match");
    n["coverage"]["status"] = json!("partial");
    assert!(check(Workflow::TraceSemantics, &n).is_err());
}
