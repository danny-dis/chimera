use ghost_ree::native::{inspect_native, NativeEngine, NativeOperation, NativeQuery};
use ghost_ree::{Config, Request};
use std::path::PathBuf;

fn config() -> Config {
    Config {
        node: PathBuf::from("missing-node"),
        dispatcher: PathBuf::from("missing-rea"),
        expected_version: "6.4.0".into(),
        deadline_ms: 300000,
        stdout_bytes: 8388608,
        stderr_bytes: 1048576,
        heap_mb: 256,
        max_files: 4096,
        max_input_bytes: 67108864,
    }
}
fn engine() -> NativeEngine {
    NativeEngine {
        ghidra: PathBuf::from("missing-ghidra"),
        java_home: PathBuf::from("missing-java"),
        heap_mb: 512,
        allow_execution: false,
        allow_loopback: false,
    }
}
fn query(selector: &str) -> NativeQuery {
    NativeQuery {
        operation: NativeOperation::Function,
        selector: selector.into(),
        length: None,
    }
}

#[test]
fn native_selector_is_explicit_bounded_literal_data() {
    for value in ["", " ", "a\0b", "a\nb", "a\rb", "a\tb", &"x".repeat(257)] {
        assert!(query(value).validate().is_err(), "admitted {value:?}");
    }
    for value in [
        "ghost_score",
        "0x180001000",
        "name::function",
        "--literal-symbol",
    ] {
        let q = query(value);
        q.validate().unwrap();
        assert_eq!(q.parameters(), serde_json::json!({"procedure":value}));
        let args = q.arguments("C:/fixture/approved.dll");
        assert!(args.contains(&format!("--procedure={value}")));
        assert!(args.contains(&"--provider=ghidra".to_string()));
    }
}

#[test]
fn native_operation_contract_cannot_select_mutation_or_runtime_commands() {
    use clap::ValueEnum;
    assert_eq!(
        NativeOperation::value_variants(),
        &[
            NativeOperation::Function,
            NativeOperation::Instructions,
            NativeOperation::SearchProcedures,
            NativeOperation::Overview,
            NativeOperation::Xrefs,
            NativeOperation::ReadBytes,
        ]
    );
    assert_eq!(
        NativeOperation::from_str("xrefs", false).unwrap(),
        NativeOperation::Xrefs
    );
    assert_eq!(NativeOperation::Xrefs.operation(), "xrefs");
    for operation in [
        "setup",
        "shell",
        "annotate-native-function",
        "observe-native-calls",
    ] {
        assert!(NativeOperation::from_str(operation, false).is_err());
    }
    let instruction = NativeQuery {
        operation: NativeOperation::Instructions,
        selector: "f".into(),
        length: None,
    };
    assert_eq!(
        instruction.operation.operation(),
        "read_function_instructions"
    );
    assert_eq!(query("f").operation.operation(), "analyze_function");
    assert!(serde_json::from_str::<NativeQuery>(
        r#"{"operation":"function","selector":"f","snapshot":"escape"}"#
    )
    .is_err());
}

#[tokio::test]
async fn native_authorization_fails_before_output_or_runtime_access() {
    let temporary = tempfile::tempdir().unwrap();
    let request = Request {
        allowed_root: temporary.path().into(),
        target: temporary.path().join("unopened.dll"),
        output: temporary.path().join("not-created"),
        trusted_local: true,
    };
    let error = inspect_native(&config(), &request, &query("f"), &engine())
        .await
        .unwrap_err();
    assert!(error.to_string().contains("engine execution"), "{error:#}");
    assert!(!request.output.exists());
}

#[tokio::test]
async fn native_loopback_permission_is_separate_from_engine_execution() {
    let temporary = tempfile::tempdir().unwrap();
    let request = Request {
        allowed_root: temporary.path().into(),
        target: temporary.path().join("unopened.dll"),
        output: temporary.path().join("not-created"),
        trusted_local: true,
    };
    let mut engine = engine();
    engine.allow_execution = true;
    let error = inspect_native(&config(), &request, &query("f"), &engine)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("loopback"), "{error:#}");
    assert!(!request.output.exists());
}
