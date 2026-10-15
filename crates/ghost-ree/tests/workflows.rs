use ghost_ree::workflows::{prepare_workflow, Workflow};
use serde_json::json;

#[test]
fn callers_cannot_replace_bound_evidence() {
    for key in ["application", "left", "right", "source"] {
        assert!(prepare_workflow(Workflow::TraceFeature, &json!({key: null}), 1).is_err());
    }
}
#[test]
fn feature_trace_requires_literal_seed_and_explicit_direction() {
    assert!(prepare_workflow(Workflow::TraceFeature, &json!({}), 1).is_err());
    assert!(prepare_workflow(
        Workflow::TraceFeature,
        &json!({"seed":{"kind":"string","value":"search-result"},"direction":"both"}),
        1
    )
    .is_ok());
    assert!(prepare_workflow(
        Workflow::TraceFeature,
        &json!({"seed":{"kind":"regex","value":".*"},"direction":"both"}),
        1
    )
    .is_err());
}
#[test]
fn comparison_requires_two_verified_inputs() {
    assert!(prepare_workflow(Workflow::CompareVersions, &json!({}), 1).is_err());
    assert!(prepare_workflow(Workflow::CompareVersions, &json!({}), 2).is_ok());
}
#[test]
fn view_is_bounded_and_unknown_options_rejected() {
    assert!(prepare_workflow(
        Workflow::View,
        &json!({"view":{"kind":"page","collection":"modules","offset":0,"limit":33}}),
        1
    )
    .is_err());
    assert!(prepare_workflow(
        Workflow::View,
        &json!({"view":{"kind":"summary"},"execute":true}),
        1
    )
    .is_err());
    assert!(prepare_workflow(Workflow::View, &json!({"view":{"kind":"summary"}}), 1).is_ok());
}

#[test]
fn pinned_upstream_semantic_query_and_export_selectors_are_accepted() {
    assert!(prepare_workflow(Workflow::TraceSemantics,&json!({"query":{"seed":{"kind":"literal","value":"search-result"},"direction":"forward-influence"}}),1).is_ok());
    assert!(prepare_workflow(Workflow::CompareExportShapes,&json!({"left_module_path":"search.js","left_export_name":"search","right_module_path":"search.js","right_export_name":"search"}),2).is_ok());
    assert!(prepare_workflow(
        Workflow::View,
        &json!({"view":{"kind":"item","collection":"modules","selector":{"path":"search.js"}}}),
        1
    )
    .is_ok());
    assert!(prepare_workflow(
        Workflow::TraceFeature,
        &json!({"seed":{"kind":"node-id","value":"id"},"direction":"incoming"}),
        1
    )
    .is_ok());
}
