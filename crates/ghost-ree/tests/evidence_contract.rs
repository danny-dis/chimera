use ghost_ree::summarize;
use serde_json::{json, Value};
use std::path::Path;

// Synthetic narrow-contract fixture, NOT captured REA evidence.
fn evidence() -> Value {
    json!({
        "evidence_id":format!("ev_{}", "a".repeat(64)),
        "operation":"analyze_javascript_application",
        "predicate_type":"rea.javascript-application-analysis",
        "provider":{"id":"rea-javascript-application","name":"REA analyzer","version":"1"},
        "analysis_profile":null,"raw_result":null,"confidence":"derived","authority":"shipped-artifact",
        "subject":{"digest":{"sha256":"b".repeat(64)},"local_path":"/fixture","format":"directory"},
        "limitations":["Static inspection does not prove runtime execution."],
        "normalized_result":{
            "input_path":"/fixture","format":"directory","root_artifact_sha256":"b".repeat(64),
            "integrity_contradictions":[],"statistics":{"parsed_javascript_files":2},
            "graph":{"schema":"JavaScriptApplicationGraph", "nodes":[],"edges":[],
                "coverage":{"status":"partial","truncated":true,"omitted_count":1,"limits":[{"name":"fixture limit","value":1,"unit":"items"}]}},
            "limitations":["One file unobserved"]
        }
    })
}
fn project(v: &Value) -> anyhow::Result<ghost_ree::Report> {
    summarize(&serde_json::to_vec(v)?, Path::new("/fixture"))
}
#[test]
fn preserves_partial_coverage_and_limits() {
    let report = project(&evidence()).unwrap();
    assert_eq!(report.coverage["status"], "partial");
    assert_eq!(report.coverage["truncated"], true);
    assert!(report
        .limitations
        .iter()
        .any(|x| x == "One file unobserved"));
    assert!(!report.runtime_verified);
}
#[test]
fn missing_profile_is_not_null_profile() {
    let mut v = evidence();
    v.as_object_mut().unwrap().remove("analysis_profile");
    assert!(project(&v).is_err());
}
#[test]
fn mismatched_digest_and_target_are_rejected() {
    let mut v = evidence();
    v["normalized_result"]["root_artifact_sha256"] = json!("c".repeat(64));
    assert!(project(&v).is_err());
    let mut v = evidence();
    v["normalized_result"]["input_path"] = json!("/other");
    assert!(project(&v).is_err());
}
#[test]
fn malformed_or_wrong_operation_cannot_be_success() {
    assert!(summarize(b"{invalid", Path::new("/fixture")).is_err());
    let mut v = evidence();
    v["operation"] = json!("execute_arbitrary_target");
    assert!(project(&v).is_err());
    let mut v = evidence();
    v["evidence_id"] = json!("ev_not_a_digest");
    assert!(project(&v).is_err());
}
#[test]
fn missing_coverage_and_contradictory_coverage_are_rejected() {
    let mut v = evidence();
    v["normalized_result"]["graph"]
        .as_object_mut()
        .unwrap()
        .remove("coverage");
    assert!(project(&v).is_err());
    let mut v = evidence();
    v["normalized_result"]["graph"]["coverage"]["status"] = json!("complete");
    assert!(project(&v).is_err());
}
#[test]
fn integrity_contradiction_cannot_be_success() {
    let mut v = evidence();
    v["normalized_result"]["integrity_contradictions"] = json!([{"reason":"mismatch"}]);
    assert!(project(&v).is_err());
}
#[test]
fn rejects_invalid_status_dependent_coverage_and_limits() {
    for coverage in [
        json!({"status":"partial","truncated":true,"omitted_count":0,"limits":[]}),
        json!({"status":"unknown","truncated":true,"omitted_count":-1,"limits":[false]}),
        json!({"status":"unavailable","truncated":false,"omitted_count":3,"limits":[]}),
        json!({"status":"partial","truncated":false,"omitted_count":"unknown","limits":[]}),
        json!({"status":"partial","truncated":false,"omitted_count":null,"limits":[{"name":"bad","value":-1,"unit":"items"}]}),
    ] {
        let mut v = evidence();
        v["normalized_result"]["graph"]["coverage"] = coverage.clone();
        assert!(project(&v).is_err(), "accepted invalid coverage {coverage}");
    }
}
#[test]
fn module_count_counts_source_modules_not_export_projection_roles() {
    let mut v = evidence();
    v["normalized_result"]["graph"]["nodes"] = json!([
        {"kind":"javascript-module","observations":[{"properties":{"semantic_role":"source-module","path":"a.js"}}]},
        {"kind":"javascript-module","observations":[{"properties":{"semantic_role":"source-module","path":"b.js"}}]},
        {"kind":"javascript-module","observations":[{"properties":{"semantic_role":"export-return-shapes","module_path":"a.js"}}]}
    ]);
    assert_eq!(project(&v).unwrap().module_count, 2);
}
