//! Synthetic byte-read request contracts. No engine or target execution.
use ghost_ree::native::NativeQuery;
use serde_json::json;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[test]
fn bytes_missing_length_fails_validation_and_malformed_lengths_fail_decoding() {
    let missing: NativeQuery = serde_json::from_value(json!({
        "operation":"read-bytes","selector":"0x1"
    }))
    .unwrap();
    assert!(missing.validate().is_err());
    for operation in [
        "read-bytes",
        "xrefs",
        "function",
        "instructions",
        "search-procedures",
        "overview",
    ] {
        for length in [
            json!(null),
            json!(true),
            json!(-1),
            json!(1.5),
            json!("4"),
            json!(4294967296_u64),
        ] {
            assert!(
                serde_json::from_value::<NativeQuery>(json!({
                    "operation":operation,"selector":"0x1","length":length
                }))
                .is_err(),
                "malformed length admitted for {operation}"
            );
        }
    }
    let ordinary: NativeQuery =
        serde_json::from_value(json!({"operation":"xrefs","selector":"f"})).unwrap();
    assert_eq!(
        serde_json::to_value(ordinary).unwrap(),
        json!({"operation":"xrefs","selector":"f"})
    );
}

#[test]
fn bytes_rejects_malformed_or_contradictory_observations() {
    let valid = json!({"address":"0x180001000", "requested_bytes":4,
        "returned_bytes":4,"bytes_hex":"01020304","complete":true});
    for key in [
        "address",
        "requested_bytes",
        "returned_bytes",
        "bytes_hex",
        "complete",
    ] {
        let mut result = valid.clone();
        result.as_object_mut().unwrap().remove(key);
        assert!(project("0x180001000", 4, result).is_err(), "missing {key}");
    }
    for (key, value) in [
        ("address", json!("not-an-address")),
        ("address", json!("0XABC")),
        ("requested_bytes", json!(0)),
        ("requested_bytes", json!(65537)),
        ("requested_bytes", json!(4.5)),
        ("returned_bytes", json!(-1)),
        ("returned_bytes", json!(5)),
        ("returned_bytes", json!(true)),
        ("bytes_hex", json!("0102")),
        ("bytes_hex", json!("0102030A")),
        ("bytes_hex", json!("0102030g")),
        ("bytes_hex", json!(null)),
        ("complete", json!(false)),
        ("complete", json!(1)),
        ("extra", json!(null)),
    ] {
        let mut result = valid.clone();
        result[key] = value;
        assert!(
            project("0x180001000", 4, result).is_err(),
            "admitted bad {key}"
        );
    }
    for result in [json!(null), json!([]), json!("bytes"), json!(42)] {
        assert!(project("0x180001000", 4, result).is_err());
    }
}

#[test]
fn bytes_retains_canonical_output_spelling_and_literal_input_separately() {
    let result = json!({"address":"0x00000001", "requested_bytes":4,
        "returned_bytes":0,"bytes_hex":"","complete":false});
    let report = project("0X01", 4, result.clone()).unwrap();
    assert_eq!(report["parameters"], json!({"address":"0X01","length":4}));
    assert_eq!(report["normalized_result"], result);
}

#[test]
fn bytes_rejects_a_different_requested_span() {
    let result = json!({"address":"0x180001000", "requested_bytes":5,
        "returned_bytes":4,"bytes_hex":"01020304","complete":false});
    assert!(
        project("0x180001000", 4, result).is_err(),
        "accepted a different requested length"
    );
}

#[test]
fn bytes_requires_an_explicit_provider_address_not_positional_options() {
    for selector in [
        "--json",
        "--help",
        "not_an_address",
        "0x",
        "ram:dead",
        ":0x1",
        "ram%:0x1",
    ] {
        let query: NativeQuery = serde_json::from_value(json!({
            "operation":"read-bytes", "selector":selector, "length":4
        }))
        .unwrap();
        assert!(
            query.validate().is_err(),
            "admitted byte address {selector}"
        );
    }
    for selector in ["0x0001", "0XDeAd", "dead", "ram%2fspace:0X00AF", "%41:0x01"] {
        let query: NativeQuery = serde_json::from_value(json!({
            "operation":"read-bytes", "selector":selector, "length":4
        }))
        .unwrap();
        query.validate().unwrap();
        assert_eq!(query.parameters()["address"], selector);
        assert_eq!(query.arguments("C:/fixture.dll")[2], selector);
    }
}

fn project(selector: &str, length: u32, result: Value) -> anyhow::Result<Value> {
    let directory = tempfile::tempdir()?;
    let target = directory.path().join("synthetic.dll");
    std::fs::write(&target, b"synthetic byte evidence; never executable")?;
    let target = target.canonicalize()?;
    let digest = format!("{:x}", Sha256::digest(std::fs::read(&target)?));
    let query: NativeQuery = serde_json::from_value(json!({
        "operation":"read-bytes", "selector":selector, "length":length
    }))?;
    let provider = json!({"id":"ghidra", "name":"Ghidra", "version":"12.1.4"});
    let evidence = json!({
        "evidence_id":format!("ev_{}", "a".repeat(64)),
        "subject":{"name":"synthetic.dll", "local_path":target, "format":"pe",
            "architecture":"x86_64", "digest":{"sha256":digest}},
        "provider":provider,
        "analysis_profile":{"provider":provider,"parameters":{"fixture":true},"digest":"b".repeat(64)},
        "predicate_type":"rea.analysis", "operation":"read_bytes",
        "parameters":{"address":selector,"length":length}, "raw_result":null,
        "normalized_result":result, "confidence":"observed", "authority":"shipped-artifact",
        "environment":null,"limitations":["Static provider memory, not runtime memory."],
        "locations":[],"evidence_links":[]
    });
    Ok(serde_json::to_value(ghost_ree::native::summarize_native(
        &serde_json::to_vec(&evidence)?,
        &target,
        &query,
        &digest,
    )?)?)
}

#[test]
fn bytes_preserves_complete_partial_and_empty_observations() {
    for (returned, bytes, complete) in [(4, "01020304", true), (2, "0102", false), (0, "", false)] {
        let result = json!({"address":"0x180001000","requested_bytes":4,
            "returned_bytes":returned,"bytes_hex":bytes,"complete":complete});
        let report = project("0x180001000", 4, result.clone()).unwrap();
        assert_eq!(report["normalized_result"], result);
        assert_eq!(report["runtime_verified"], false);
        assert_eq!(report["reconstruction_authorized"], false);
    }
}

#[test]
fn bytes_requires_length_within_cap_and_rejects_unused_lengths() {
    for length in [json!(0), json!(65537)] {
        let query: NativeQuery = serde_json::from_value(json!({
            "operation":"read-bytes", "selector":"0x180001000", "length":length
        }))
        .unwrap();
        assert!(query.validate().is_err(), "admitted length {length}");
    }
    for operation in [
        "function",
        "instructions",
        "xrefs",
        "search-procedures",
        "overview",
    ] {
        let mut query: NativeQuery = serde_json::from_value(json!({
            "operation":operation, "selector":if operation == "overview" { "" } else { "f" }
        }))
        .unwrap();
        query.length = Some(1);
        assert!(
            query.validate().is_err(),
            "unused length admitted for {operation}"
        );
    }
    for length in [1, 65536] {
        let query: NativeQuery = serde_json::from_value(json!({
            "operation":"read-bytes", "selector":"0x180001000", "length":length
        }))
        .unwrap();
        query.validate().unwrap();
    }
}

#[test]
fn bytes_deserializes_and_binds_explicit_bounded_request() {
    let query: NativeQuery = serde_json::from_value(json!({
        "operation":"read-bytes", "selector":"0x180001000", "length":16
    }))
    .expect("typed read-bytes request must be available");
    query.validate().unwrap();
    assert_eq!(query.operation.operation(), "read_bytes");
    assert_eq!(
        query.parameters(),
        json!({"address":"0x180001000","length":16})
    );
    assert_eq!(
        query.arguments("C:/fixture/approved.dll"),
        vec![
            "read-bytes",
            "C:/fixture/approved.dll",
            "0x180001000",
            "--length=16",
            "--provider=ghidra",
            "--json"
        ]
    );
}
