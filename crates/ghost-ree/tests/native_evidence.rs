//! Synthetic projection contracts only: no engine qualification or semantic-ID authentication.
use ghost_ree::native::{summarize_native, NativeOperation, NativeQuery};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tempfile::TempDir;
#[path = "native_support/body_cases.rs"]
mod body_cases;

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

struct Fixture {
    _dir: TempDir,
    target: PathBuf,
    digest: String,
    query: NativeQuery,
    value: Value,
}
impl Fixture {
    fn new(instructions: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("synthetic.dll");
        // Deliberately not a PE: admission binds bytes, not executable validity.
        std::fs::write(&target, b"synthetic static bytes, never executable").unwrap();
        let target = target.canonicalize().unwrap();
        let digest = hash(&std::fs::read(&target).unwrap());
        let query = NativeQuery {
            operation: if instructions {
                NativeOperation::Instructions
            } else {
                NativeOperation::Function
            },
            selector: "synthetic_entry".into(),
            length: None,
        };
        let procedure = json!({"address":"0x140001000","name":"synthetic_entry",
            "classification":{"external":false,"thunk":false,"thunk_target":null,
                "provenance":"ghidra-function-manager"},
            "body":{"available":true,"provenance":"ghidra-function-body-address-set",
                "ranges":[{"start":"0x140001000","end":"0x140001000"}],
                "total_bytes":1,"span_bytes":1,"non_contiguous":false,"contains_entry":true}});
        let limitations = json!([
            "Synthetic only: indirect/computed targets remain unknown.",
            "Ghidra provider inference is not runtime verification."
        ]);
        let mut result = if instructions {
            json!({"procedure":procedure,"instructions":["0x140001000 RET"],"limitations":limitations})
        } else {
            json!({"procedure":procedure,"pseudocode":"return;","assembly":["0x140001000 RET"],
                "comments":[],"callers":[],"callees":[],"incoming_references":[],
                "outgoing_references":[],"unresolved_calls":[{"address":"0x140001000",
                    "reason":"Computed target unknown; not evidence of no calls."}],
                "referenced_strings":[],"referenced_names":[],"basic_blocks":[],
                "native_api":{"available":false,"reason":"synthetic unavailable"},
                "native_value_flow":{"available":false,"reason":"synthetic unavailable"},
                "limitations":limitations})
        };
        if !instructions {
            result["procedure"]["signature"] = Value::Null;
            result["procedure"]["locals"] = json!([]);
        }
        let provider = json!({"id":"ghidra","name":"Ghidra","version":"12.1.4"});
        let value = json!({"evidence_id":format!("ev_{}", "a".repeat(64)),
            "subject":{"name":"synthetic.dll","digest":{"sha256":digest},"format":"pe",
                "architecture":"x86_64","local_path":target},
            "provider":provider,"analysis_profile":{"provider":provider,
                "parameters":{"synthetic_profile":true},"digest":"b".repeat(64)},
            "predicate_type":"rea.analysis","operation":query.operation.operation(),
            "parameters":query.parameters(),"raw_result":null,"normalized_result":result,
            "confidence":"observed","authority":"shipped-artifact","environment":null,
            "limitations":["Synthetic envelope limitation."],
            "locations":[{"kind":"address","address":"0x140001000"}],"evidence_links":[]});
        Self {
            _dir: dir,
            target,
            digest,
            query,
            value,
        }
    }
    fn project(&self) -> anyhow::Result<Value> {
        Ok(serde_json::to_value(summarize_native(
            &serde_json::to_vec(&self.value)?,
            &self.target,
            &self.query,
            &self.digest,
        )?)?)
    }
}

#[test]
fn accepts_both_operations_without_runtime_or_reconstruction_promotion() {
    for instructions in [false, true] {
        let f = Fixture::new(instructions);
        let report = f.project().unwrap();
        assert_eq!(report["schema"], "ghost-ree-native-report-v1");
        for key in [
            "evidence_id",
            "provider",
            "analysis_profile",
            "operation",
            "parameters",
            "normalized_result",
            "locations",
            "evidence_links",
            "environment",
        ] {
            assert_eq!(report[key], f.value[key], "{key}");
        }
        assert_eq!(report["artifact_sha256"], f.digest);
        assert_eq!(
            report["raw_sha256"],
            hash(&serde_json::to_vec(&f.value).unwrap())
        );
        assert_eq!(report["runtime_verified"], false);
        assert_eq!(report["reconstruction_authorized"], false);
        assert!(report.get("raw_result").is_none());
    }
}

#[test]
fn preserves_null_native_facts_uncertainty_and_full_limitations() {
    let mut f = Fixture::new(false);
    f.value["normalized_result"]["native_api"] = Value::Null;
    f.value["normalized_result"]["native_value_flow"] = Value::Null;
    let long = "Ghidra provider: unknown indirect target; ".repeat(100);
    f.value["normalized_result"]["limitations"] = json!(vec![long.clone(); 80]);
    f.value["limitations"] = json!(["envelope", "envelope"]);
    let report = f.project().unwrap();
    assert_eq!(report["normalized_result"], f.value["normalized_result"]);
    let limits = report["limitations"].as_array().unwrap();
    assert_eq!(limits.len(), 82);
    assert_eq!(limits[0], "envelope");
    assert_eq!(limits[1], "envelope");
    assert_eq!(limits[81], long);
}

#[test]
fn rejects_identity_query_profile_and_envelope_substitutions() {
    let changes = [
        ("/subject/local_path", json!("not-the-target.dll")),
        ("/subject/digest/sha256", json!("c".repeat(64))),
        ("/subject/format", json!("elf")),
        ("/subject/architecture", json!("invented")),
        ("/provider/id", json!("hopper")),
        ("/provider/name", json!("")),
        ("/provider/version", json!("12.0")),
        ("/parameters/procedure", json!("other")),
        ("/analysis_profile", Value::Null),
        ("/analysis_profile/provider/id", json!("hopper")),
        ("/analysis_profile/provider/name", json!("different")),
        ("/analysis_profile/provider/version", json!("12.0")),
        ("/analysis_profile/parameters", json!([])),
        ("/analysis_profile/digest", json!("invalid")),
        ("/operation", json!("read_function_instructions")),
        ("/predicate_type", json!("other")),
        ("/confidence", json!("inferred")),
        ("/authority", json!("controlled-replay")),
        ("/evidence_id", json!(format!("ev_{}", "A".repeat(64)))),
        ("/locations", json!([{"kind":"invented"}])),
        ("/evidence_links", json!(["invalid"])),
        ("/environment", json!({})),
    ];
    for (pointer, replacement) in changes {
        let mut f = Fixture::new(false);
        *f.value.pointer_mut(pointer).unwrap() = replacement;
        assert!(f.project().is_err(), "accepted {pointer}");
    }
}

#[test]
fn only_instructions_allows_the_observed_null_document_default() {
    for instructions in [false, true] {
        let mut f = Fixture::new(instructions);
        f.value["parameters"]["document"] = Value::Null;
        assert_eq!(f.project().is_ok(), instructions);
        f.value["parameters"]["document"] = json!("other");
        assert!(f.project().is_err());
        f.value["parameters"]
            .as_object_mut()
            .unwrap()
            .remove("document");
        f.value["parameters"]["extra"] = Value::Null;
        assert!(f.project().is_err());
    }
}

#[test]
fn rejects_missing_concrete_result_and_envelope_fields() {
    for instructions in [false, true] {
        let f = Fixture::new(instructions);
        let keys: Vec<_> = f.value["normalized_result"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        for key in keys.iter().filter(|k| k.as_str() != "unresolved_calls") {
            let mut candidate = Fixture::new(instructions);
            candidate.value["normalized_result"]
                .as_object_mut()
                .unwrap()
                .remove(key);
            assert!(
                candidate.project().is_err(),
                "accepted missing result {key}"
            );
        }
        for key in [
            "raw_result",
            "locations",
            "evidence_links",
            "environment",
            "limitations",
        ] {
            let mut candidate = Fixture::new(instructions);
            candidate.value.as_object_mut().unwrap().remove(key);
            assert!(candidate.project().is_err(), "accepted missing {key}");
        }
        let mut candidate = Fixture::new(instructions);
        candidate.value["normalized_result"]["procedure"] = json!({});
        assert!(candidate.project().is_err());
    }
}

#[test]
fn rejects_malformed_duplicate_and_numeric_unsafe_json() {
    let f = Fixture::new(false);
    let valid = serde_json::to_string(&f.value).unwrap();
    for bytes in [
        b"{".to_vec(),
        b"null".to_vec(),
        format!("{{\"operation\":\"analyze_function\",{}", &valid[1..]).into_bytes(),
        valid
            .replace("\"raw_result\":null", "\"raw_result\":{\"x\":1,\"x\":2}")
            .into_bytes(),
        valid
            .replace("\"raw_result\":null", "\"raw_result\":9007199254740992")
            .into_bytes(),
        valid
            .replace("\"raw_result\":null", "\"raw_result\":1.5")
            .into_bytes(),
        format!("{valid} {{}}").into_bytes(),
    ] {
        assert!(summarize_native(&bytes, &f.target, &f.query, &f.digest).is_err());
    }
}

#[test]
fn verifies_actual_target_bytes_and_requires_a_real_target() {
    let mut f = Fixture::new(false);
    f.digest = "c".repeat(64);
    f.value["subject"]["digest"]["sha256"] = json!(f.digest);
    assert!(
        f.project().is_err(),
        "must not trust matching claimed hashes"
    );
    let f = Fixture::new(false);
    std::fs::remove_file(&f.target).unwrap();
    assert!(f.project().is_err());
}

#[test]
fn rejects_wrong_core_types_and_preserves_instruction_text() {
    for (instructions, field, bad) in [
        (true, "instructions", json!([1])),
        (false, "assembly", json!([null])),
        (false, "pseudocode", json!(false)),
        (false, "comments", json!([null])),
        (false, "pseudocode", Value::Null),
    ] {
        let mut f = Fixture::new(instructions);
        f.value["normalized_result"][field] = bad;
        assert!(f.project().is_err(), "accepted malformed {field}");
    }
    let mut f = Fixture::new(true);
    f.value["normalized_result"]["instructions"] = json!(["opaque provider text", "".repeat(0)]);
    assert_eq!(
        f.project().unwrap()["normalized_result"],
        f.value["normalized_result"]
    );
}
