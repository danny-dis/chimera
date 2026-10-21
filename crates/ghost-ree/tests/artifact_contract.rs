use ghost_ree::artifact::{summarize_artifact, ArtifactOperation};
use std::path::Path;

// Synthetic contract guard. This is not live-provider evidence.
#[test]
fn artifact_evidence_rejects_duplicate_operation_and_non_evidence_json() {
    for bytes in [
        br#"{"operation":"inspect_artifact","operation":"inspect_managed_artifact"}"#.as_slice(),
        br#"{"error":"provider failed","operation":"inspect_artifact"}"#.as_slice(),
        br#"[1,2,3]"#.as_slice(),
        br#"{"value":NaN}"#.as_slice(),
    ] {
        assert!(summarize_artifact(
            bytes,
            Path::new("missing-target"),
            ArtifactOperation::Inventory,
            None
        )
        .is_err());
    }
}

#[test]
fn operations_are_a_closed_enum_not_arbitrary_provider_commands() {
    use clap::ValueEnum;
    assert_eq!(ArtifactOperation::value_variants().len(), 4);
    for unsafe_operation in ["extract-artifact", "observe-native-calls", "setup", "shell"] {
        assert!(ArtifactOperation::from_str(unsafe_operation, false).is_err());
    }
}
