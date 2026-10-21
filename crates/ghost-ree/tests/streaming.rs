use ghost_ree::streaming::{page_modules, summarize_file};
use ghost_ree::summarize;
use serde_json::{json, Value};
use std::path::Path;

// Same narrow selected contract as evidence_contract::evidence and the provider
// fixture helper. Synthetic unit input, never live REA evidence.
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

fn write(v: &Value) -> (tempfile::TempDir, std::path::PathBuf, Vec<u8>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("evidence.json");
    let bytes = serde_json::to_vec(v).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    (dir, path, bytes)
}

#[test]
fn streamed_summary_matches_existing_fixture_semantic_json() {
    let mut v = evidence();
    v["normalized_result"]["graph"]["nodes"] = json!([
        {"kind":"javascript-module","observations":[{"properties":{"semantic_role":"source-module","path":"b.js"}}]},
        {"kind":"javascript-module","observations":[{"properties":{"semantic_role":"source-module","path":"a.js"}}]},
        {"kind":"javascript-module","observations":[{"properties":{"semantic_role":"export-return-shapes","module_path":"a.js"}}]}
    ]);
    v["normalized_result"]["graph"]["edges"] = json!([{}, {}]);
    v["normalized_result"]["semantic_graph"] = json!({"evidence_contexts":[{"state":"unknown"},{"state":"unavailable"},{"state":"observed"}]});
    let (_dir, path, bytes) = write(&v);
    let expected = summarize(&bytes, Path::new("/fixture")).unwrap();
    let actual = summarize_file(&path, Path::new("/fixture"), 1024 * 1024).unwrap();
    assert_eq!(
        serde_json::to_value(actual).unwrap(),
        serde_json::to_value(expected).unwrap()
    );
    let page = page_modules(&path, Path::new("/fixture"), 0, 32, 1024 * 1024).unwrap();
    assert_eq!(page.module_count, 2);
    assert_eq!(page.module_paths, vec!["a.js", "b.js"]);
}

#[test]
fn large_ignored_payload_is_not_replaced_by_projection() {
    let mut v = evidence();
    v["raw_result"] = json!({"payload":"x".repeat(9*1024*1024)});
    let (_dir, path, bytes) = write(&v);
    let actual = summarize_file(&path, Path::new("/fixture"), 16 * 1024 * 1024).unwrap();
    let expected = summarize(&bytes, Path::new("/fixture")).unwrap();
    assert_eq!(
        serde_json::to_value(actual).unwrap(),
        serde_json::to_value(expected).unwrap()
    );
    assert!(summarize_file(&path, Path::new("/fixture"), 8 * 1024 * 1024).is_err());
}
#[test]
fn complete_module_count_precedes_projection_and_page_limits() {
    let mut v = evidence();
    v["normalized_result"]["graph"]["nodes"]=json!((0..70).map(|i|json!({"kind":"javascript-module","observations":[{"properties":{"semantic_role":"source-module","path":format!("module-{i:03}.js")}}]})).collect::<Vec<_>>());
    let (_dir, path, _bytes) = write(&v);
    let report = summarize_file(&path, Path::new("/fixture"), 1048576).unwrap();
    assert_eq!(report.module_count, 70);
    assert_eq!(report.module_paths.len(), 32);
    assert!(report.projection_limited);
    let page = page_modules(&path, Path::new("/fixture"), 64, 32, 1048576).unwrap();
    assert_eq!(page.module_count, 70);
    assert_eq!(page.module_paths.len(), 6);
    assert!(!page.has_more);
    assert!(page_modules(&path, Path::new("/fixture"), 0, 33, 1048576).is_err());
}
#[test]
fn duplicate_selected_keys_and_trailing_json_are_rejected() {
    let (_dir, path, bytes) = write(&evidence());
    let mut trailing = bytes.clone();
    trailing.extend_from_slice(b" {}");
    std::fs::write(&path, trailing).unwrap();
    assert!(summarize_file(&path, Path::new("/fixture"), 1048576).is_err());
    let raw = String::from_utf8(bytes).unwrap().replacen(
        "\"operation\":",
        "\"operation\":\"analyze_javascript_application\",\"operation\":",
        1,
    );
    std::fs::write(&path, raw).unwrap();
    assert!(summarize_file(&path, Path::new("/fixture"), 1048576).is_err());
}
#[test]
fn missing_graph_arrays_and_profile_are_rejected() {
    for missing in ["nodes", "edges"] {
        let mut v = evidence();
        v["normalized_result"]["graph"]
            .as_object_mut()
            .unwrap()
            .remove(missing);
        let (_dir, path, _) = write(&v);
        assert!(summarize_file(&path, Path::new("/fixture"), 1048576).is_err());
    }
    let mut v = evidence();
    v.as_object_mut().unwrap().remove("analysis_profile");
    let (_dir, path, _) = write(&v);
    assert!(summarize_file(&path, Path::new("/fixture"), 1048576).is_err());
}
