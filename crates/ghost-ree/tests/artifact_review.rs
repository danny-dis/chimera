use ghost_ree::artifact::{summarize_artifact, ArtifactOperation};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

// Synthetic narrow-contract regressions: no provider or actual executable is run.
fn evidence() -> (tempfile::TempDir, std::path::PathBuf, Value, String) {
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("synthetic.exe");
    std::fs::write(&target, [0_u8; 64]).unwrap();
    let digest = format!("{:x}", Sha256::digest([0_u8; 64]));
    let value = json!({"evidence_id":format!("ev_{}","a".repeat(64)),"operation":"inspect_pe_resources",
        "predicate_type":"rea.analysis","provider":{"id":"rea-pe-resources","name":"synthetic","version":"1"},
        "subject":{"local_path":target,"format":"pe","digest":{"sha256":digest}},
        "parameters":{"path":target,"max_file_bytes":67108864,"max_entries":4096},
        "analysis_profile":null,"raw_result":null,"confidence":"observed","authority":"shipped-artifact","limitations":[],
        "normalized_result":{"artifact":{"path":target,"sha256":digest,"bytes":64},"format":"pe32","machine":332,
            "directory":{},"directories":[],"resources":[],"icon_groups":[],"coverage":{"status":"complete","examined_entries":0,"resources":0},"limitations":[]}});
    (temp, target, value, digest)
}
#[test]
fn huge_resource_entry_aggregate_returns_error_instead_of_panicking_or_wrapping() {
    let (_temp, target, mut value, digest) = evidence();
    let safe = 9_007_199_254_740_991_u64;
    let mut directories = vec![json!({"named_entries":safe,"id_entries":safe}); 1024];
    directories.push(json!({"named_entries":2048,"id_entries":0}));
    value["normalized_result"]["directories"] = json!(directories);
    let result = std::panic::catch_unwind(|| {
        summarize_artifact(
            &serde_json::to_vec(&value).unwrap(),
            &target,
            ArtifactOperation::PeResources,
            Some(&digest),
        )
    });
    assert!(result.is_ok(), "malformed resource evidence panicked");
    assert!(
        result.unwrap().is_err(),
        "overflowed resource budget accepted"
    );
}
#[test]
fn complete_managed_members_cannot_omit_mvid_or_module() {
    let (_temp, target, mut value, digest) = evidence();
    value["operation"] = json!("inspect_managed_members");
    value["provider"]["id"] = json!("rea-dotnet-static");
    value["parameters"] = json!({});
    value["normalized_result"] = json!({"artifact":{"path":target,"sha256":digest,"byte_length":64,"format":"pe"},
        "metadata":{"status":"complete","version":"v4.0.30319","table_row_counts":{}},
        "identity_scope":{"token_identity":"build-local","requires_artifact_sha256":digest,"requires_mvid":null},
        "types":[],"fields":[],"methods":[],"member_refs":[],"call_edges":[],"field_accesses":[],
        "coverage":{"state":"complete","issues":[]},"limitations":[]});
    for module in [
        None,
        Some(Value::Null),
        Some(json!({"mvid":null})),
        Some(json!({"mvid":"not-a-guid"})),
    ] {
        if let Some(module) = module {
            value["normalized_result"]["module"] = module;
        }
        assert!(summarize_artifact(
            &serde_json::to_vec(&value).unwrap(),
            &target,
            ArtifactOperation::ManagedMembers,
            Some(&digest)
        )
        .is_err());
    }
}
