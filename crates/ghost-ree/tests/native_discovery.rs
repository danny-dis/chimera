//! Discovery query contracts; synthetic tests do not qualify real Ghidra execution.
use ghost_ree::native::NativeQuery;
use serde_json::json;

#[test]
fn literal_procedure_search_does_not_require_a_known_function_selector() {
    let decoded = serde_json::from_value::<NativeQuery>(json!({
        "operation": "search-procedures", "selector": "ghost_"
    }));
    assert!(
        decoded.is_ok(),
        "native literal discovery operation is missing: {decoded:?}"
    );
    let query = decoded.unwrap();
    query.validate().unwrap();
    assert_eq!(query.operation.operation(), "search_procedures");
    assert_eq!(
        query.parameters(),
        json!({"pattern":"ghost_","mode":"literal","case_sensitive":false})
    );
    assert_eq!(
        query.arguments("C:/fixture/native.dll"),
        vec![
            "search",
            "C:/fixture/native.dll",
            "--pattern=ghost_",
            "--kind=procedures",
            "--mode=literal",
            "--provider=ghidra",
            "--json"
        ]
    );
}
