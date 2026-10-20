//! Candidate RED tests for direct Ghidra xrefs discovery evidence.
//! They create plain bytes only; no native engine or target program is launched.
use ghost_ree::native::{summarize_native, NativeQuery};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tempfile::TempDir;

const SELECTOR: &str = "0x180001000";

struct Fixture {
    _directory: TempDir,
    target: PathBuf,
    digest: String,
    query: NativeQuery,
    value: Value,
}

fn xrefs_query(selector: &str) -> NativeQuery {
    serde_json::from_value(json!({ "operation": "xrefs", "selector": selector }))
        .expect("NativeQuery must admit the xrefs operation")
}

impl Fixture {
    fn new(selector: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let target = directory.path().join("synthetic.dll");
        std::fs::write(
            &target,
            b"plain synthetic bytes; never execute this fixture",
        )
        .unwrap();
        let target = target.canonicalize().unwrap();
        let digest = format!("{:x}", Sha256::digest(std::fs::read(&target).unwrap()));
        let query = xrefs_query(selector);
        let provider = json!({ "id": "ghidra", "name": "Ghidra", "version": "12.1.4" });
        let value = json!({
            "evidence_id": format!("ev_{}", "a".repeat(64)),
            "subject": {
                "name": "synthetic.dll",
                "local_path": target,
                "format": "pe",
                "architecture": "x86_64",
                "digest": { "sha256": digest }
            },
            "provider": provider,
            "analysis_profile": {
                "provider": provider,
                "parameters": { "fixture": true },
                "digest": "b".repeat(64)
            },
            "predicate_type": "rea.analysis",
            "operation": "xrefs",
            "parameters": { "address": selector },
            "raw_result": null,
            "normalized_result": ["0x180001020", "ram:0x180001030"],
            "confidence": "observed",
            "authority": "shipped-artifact",
            "environment": null,
            "limitations": ["Provider-defined static references may be incomplete."],
            "locations": [],
            "evidence_links": []
        });
        assert_eq!(
            value.as_object().unwrap().len(),
            15,
            "fixture is the exact evidence envelope"
        );
        Self {
            _directory: directory,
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
fn xrefs_deserializes_and_binds_the_direct_ghidra_request() {
    let fixture = Fixture::new(SELECTOR);
    fixture.query.validate().unwrap();
    assert_eq!(fixture.query.parameters(), json!({ "address": SELECTOR }));
    assert_eq!(
        fixture.query.arguments("C:/target/synthetic.dll"),
        vec![
            "xrefs",
            "C:/target/synthetic.dll",
            "--address=0x180001000",
            "--provider=ghidra",
            "--json",
        ]
    );

    assert_eq!(
        fixture.value["provider"],
        json!({ "id": "ghidra", "name": "Ghidra", "version": "12.1.4" })
    );
    assert_eq!(
        fixture.value["analysis_profile"]["provider"],
        fixture.value["provider"]
    );
    let report = fixture.project().unwrap();
    assert_eq!(
        report["normalized_result"],
        fixture.value["normalized_result"]
    );
    assert_eq!(report["runtime_verified"], false);
    assert_eq!(report["reconstruction_authorized"], false);
}

#[test]
fn xrefs_rejects_noncanonical_output_coordinates() {
    for coordinate in [
        "",
        "not-an-address",
        "0X0",
        "0xA",
        "0x",
        "ram%2fspace:0x0",
        "ram space:0x0",
        "ram:0X0",
        "ram%:0x0",
        "ram:0x0\n",
        ":0x1",
        "ram:0x1:0x2",
        "ram%GG:0x1",
        "ram%0:0x1",
        "rám:0x1",
    ] {
        let mut fixture = Fixture::new(SELECTOR);
        fixture.value["normalized_result"] = json!([coordinate]);
        let error = fixture
            .project()
            .expect_err(&format!("accepted noncanonical xref {coordinate:?}"));
        assert!(
            error.to_string().contains("native xref coordinate"),
            "unexpected error: {error:#}"
        );
    }
}

#[test]
fn xrefs_preserves_canonical_arrays_without_normalization() {
    for result in [
        json!([]),
        json!([
            "0x0001",
            "0x0",
            "0x0001",
            "ram%20space:0x0001",
            "%41:0x01",
            "A:0x1",
            "ram%2Fspace:0x0",
            "ram%FF%00:0x0",
            "._~-:0xabc",
            "0x10000000000000000"
        ]),
        json!([format!("0x{}", "f".repeat(512))]),
    ] {
        let mut f = Fixture::new(SELECTOR);
        f.value["normalized_result"] = result.clone();
        let report = f.project().unwrap();
        assert_eq!(report["normalized_result"], result);
        assert_eq!(report["limitations"], f.value["limitations"]);
        assert_eq!(report["runtime_verified"], false);
        assert_eq!(report["reconstruction_authorized"], false);
    }
}
#[test]
fn xrefs_rejects_non_array_or_non_string_results() {
    for result in [
        json!(null),
        json!({}),
        json!("0x1"),
        json!([1]),
        json!([null]),
        json!([{}]),
        json!(["0x1", true]),
    ] {
        let mut f = Fixture::new(SELECTOR);
        f.value["normalized_result"] = result;
        assert!(f.project().is_err());
    }
}
#[test]
fn xrefs_retains_broad_literal_input_selectors() {
    for selector in [
        "ghost_scale",
        "0XDEAD",
        "0xDeAd",
        "ram%2fspace:0XDEAD",
        "--literal=value",
    ] {
        let f = Fixture::new(selector);
        f.query.validate().unwrap();
        assert_eq!(
            f.query.arguments("C:/target.dll")[2],
            format!("--address={selector}")
        );
        assert_eq!(
            f.project().unwrap()["parameters"],
            json!({"address":selector})
        );
    }
}
#[test]
fn xrefs_enforces_existing_literal_selector_bounds() {
    for selector in [
        "".to_owned(),
        "  ".to_owned(),
        "x".repeat(257),
        "ghost\nscale".to_owned(),
        "ghost\0scale".to_owned(),
        "ghost\u{7f}".to_owned(),
    ] {
        assert!(
            xrefs_query(&selector).validate().is_err(),
            "accepted {selector:?}"
        );
    }
    for selector in ["x".repeat(256), "λ".repeat(256)] {
        xrefs_query(&selector).validate().unwrap();
    }
    assert!(serde_json::from_value::<NativeQuery>(
        json!({"operation":"xrefs","selector":"ghost_scale","length":1})
    )
    .is_err());
}
#[test]
fn xrefs_requires_the_exact_evidence_envelope() {
    let mut f = Fixture::new(SELECTOR);
    let original = f.value.clone();
    let keys: Vec<_> = original.as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys.len(), 15);
    for key in keys {
        f.value = original.clone();
        f.value.as_object_mut().unwrap().remove(&key);
        assert!(f
            .project()
            .expect_err(&format!("missing {key} accepted"))
            .to_string()
            .contains("envelope fields"));
    }
    f.value = original;
    f.value["extra"] = json!(null);
    assert!(f
        .project()
        .unwrap_err()
        .to_string()
        .contains("envelope fields"));
}
#[test]
fn xrefs_rejects_request_rebinding_and_provider_defaults() {
    for parameters in [
        json!({"address":"0x0180001000"}),
        json!({"procedure":SELECTOR}),
        json!({"address":SELECTOR,"document":null}),
        json!({}),
        json!(null),
    ] {
        let mut f = Fixture::new(SELECTOR);
        f.value["parameters"] = parameters;
        assert!(f
            .project()
            .unwrap_err()
            .to_string()
            .contains("parameters mismatch"));
    }
    let mut f = Fixture::new("ghost_scale");
    f.value["parameters"] = json!({"address":SELECTOR});
    assert!(f
        .project()
        .unwrap_err()
        .to_string()
        .contains("parameters mismatch"));
}
#[test]
fn xrefs_rejects_wrong_observation_and_profile_identity() {
    for (pointer, value) in [
        ("/operation", json!("analyze_function")),
        ("/provider/id", json!("rea-workflow")),
        ("/provider/name", json!("Other")),
        ("/provider/version", json!(null)),
        ("/provider/version", json!("12.1.3")),
        ("/analysis_profile/provider/id", json!("other")),
        ("/analysis_profile/provider/name", json!("Other")),
        ("/analysis_profile/provider/version", json!(null)),
        ("/analysis_profile/parameters", json!([])),
        ("/analysis_profile/digest", json!("invalid")),
        ("/confidence", json!("derived")),
        ("/authority", json!("source")),
        ("/predicate_type", json!("other")),
        ("/evidence_id", json!("ev_bad")),
    ] {
        let mut f = Fixture::new(SELECTOR);
        *f.value.pointer_mut(pointer).unwrap() = value;
        assert!(f.project().is_err(), "accepted mismatch at {pointer}");
    }
}
#[test]
fn xrefs_rejects_subject_identity_or_retained_byte_changes() {
    for (pointer, value) in [
        ("/subject/digest/sha256", json!("c".repeat(64))),
        ("/subject/format", json!("elf")),
        (
            "/subject/local_path",
            json!("C:/ghost-ree-nonexistent-xrefs-fixture14"),
        ),
    ] {
        let mut f = Fixture::new(SELECTOR);
        *f.value.pointer_mut(pointer).unwrap() = value;
        assert!(f.project().is_err(), "accepted mismatch at {pointer}");
    }
    let f = Fixture::new(SELECTOR);
    std::fs::write(&f.target, b"different inert bytes").unwrap();
    assert!(f
        .project()
        .unwrap_err()
        .to_string()
        .contains("target bytes mismatch"));
}
#[test]
fn xrefs_keeps_duplicate_json_key_refusal() {
    let f = Fixture::new(SELECTOR);
    let original = serde_json::to_string(&f.value).unwrap();
    let duplicate = original.replace(
        "\"operation\":\"xrefs\"",
        "\"operation\":\"xrefs\",\"operation\":\"xrefs\"",
    );
    assert_ne!(duplicate, original);
    assert!(summarize_native(duplicate.as_bytes(), &f.target, &f.query, &f.digest).is_err());
}
