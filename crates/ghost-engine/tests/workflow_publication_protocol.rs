#[allow(dead_code)]
#[path = "../src/workflow/publication_ledger.rs"]
mod publication_ledger;
#[path = "../src/workflow/publication_protocol.rs"]
mod publication_protocol;

use publication_protocol::{verify, Expected, SourceIdentity};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn fixture() -> (Expected, Value) {
    let root = if cfg!(windows) {
        "C:/controlled"
    } else {
        "/controlled"
    };
    let expected = Expected {
        source: SourceIdentity {
            repo: PathBuf::from(root).join("source"),
            commit: "a".repeat(40),
            tree: "b".repeat(40),
        },
        target: "zoey-bots/project".into(),
        ref_name: "refs/heads/release/native".into(),
        readback_path: PathBuf::from(root).join("attempt/readback.json"),
    };
    let artifact = json!({"schema_version": 1, "passed": true, "unknown_effect": false,
    "evidence": {
        "source": expected.source, "target": expected.target, "ref_name": expected.ref_name,
        "published": {"commit": "c".repeat(40), "tree": expected.source.tree},
        "api_actor_id": 292583889u64, "git_actor_id": 292583889u64,
        "source_only": true, "source_unchanged": true, "controls_unchanged": true,
        "identity_preserved": true, "defaults_preserved": true,
        "owned_cleanup": true, "remote_verified": true
    }});
    (expected, artifact)
}

fn output(expected: &Expected, artifact: &Value, bytes: &[u8]) -> Value {
    let mut result = artifact.clone();
    result["readback"] = json!({"path": expected.readback_path,
        "sha256": format!("{:x}", Sha256::digest(bytes)), "byte_len": bytes.len() as u64});
    result
}

fn refuse(artifact: &Value) {
    let (expected, _) = fixture();
    let bytes = artifact.to_string().into_bytes();
    let result = output(&expected, artifact, &bytes).to_string();
    assert!(
        verify(result.as_bytes(), &bytes, &expected).is_err(),
        "{artifact}"
    );
}

fn refuse_wire(side: bool, raw: &[u8]) {
    let (expected, artifact) = fixture();
    let bytes = artifact.to_string().into_bytes();
    let pinned = if side { raw } else { bytes.as_slice() };
    let result = output(&expected, &artifact, pinned).to_string();
    let (stdout, readback) = if side {
        (result.as_bytes(), raw)
    } else {
        (raw, pinned)
    };
    assert!(
        verify(stdout, readback, &expected).is_err(),
        "side={side}: {raw:?}"
    );
}

fn documents() -> [(bool, Value); 2] {
    let (expected, artifact) = fixture();
    let result = output(&expected, &artifact, artifact.to_string().as_bytes());
    [(false, result), (true, artifact)]
}

fn members(value: &Value, prefix: &str, paths: &mut Vec<String>) {
    if let Some(object) = value.as_object() {
        for (key, value) in object {
            let path = format!("{prefix}/{key}");
            paths.push(path.clone());
            members(value, &path, paths);
        }
    }
}

#[test]
fn valid_pinned_artifact_returns_evidence_and_ledger_pin() {
    let (expected, artifact) = fixture();
    let bytes = serde_json::to_vec_pretty(&artifact).unwrap();
    let result = output(&expected, &artifact, &bytes);
    let accepted = verify(&serde_json::to_vec(&result).unwrap(), &bytes, &expected).unwrap();
    assert_eq!(accepted.evidence.source, expected.source);
    assert_eq!(accepted.evidence.target, expected.target);
    assert_eq!(accepted.evidence.ref_name, expected.ref_name);
    assert_eq!(accepted.evidence.published.commit, "c".repeat(40));
    assert_eq!(accepted.evidence.published.tree, expected.source.tree);
    assert_eq!(
        accepted.readback.path.as_os_str(),
        expected.readback_path.as_os_str()
    );
    assert_eq!(accepted.readback.byte_len, bytes.len() as u64);
    assert_eq!(
        accepted.readback.sha256,
        format!("{:x}", Sha256::digest(&bytes))
    );
}

#[test]
fn every_field_is_mandatory_strictly_typed_and_nonduplicated() {
    for (side, document) in documents() {
        let mut paths = Vec::new();
        members(&document, "", &mut paths);
        for path in paths {
            let (parent, key) = path.rsplit_once('/').unwrap();
            let mut missing = document.clone();
            let object = missing
                .pointer_mut(parent)
                .unwrap()
                .as_object_mut()
                .unwrap();
            object.remove(key);
            refuse_wire(side, &serde_json::to_vec(&missing).unwrap());
            let value = document.pointer(&path).unwrap();
            for wrong in json!([null, true, false, 0, 1.0, "1", [], {}])
                .as_array()
                .unwrap()
            {
                if wrong == value {
                    continue;
                }
                let mut changed = document.clone();
                *changed.pointer_mut(&path).unwrap() = wrong.clone();
                refuse_wire(side, &serde_json::to_vec(&changed).unwrap());
            }
            let container = document.pointer(parent).unwrap().to_string();
            let entry = format!("{}:{}", serde_json::to_string(key).unwrap(), value);
            let doubled = container.replacen(&entry, &format!("{entry},{entry}"), 1);
            let raw = document.to_string().replacen(&container, &doubled, 1);
            refuse_wire(side, raw.as_bytes());
        }
    }
}

#[test]
fn unknown_fields_are_refused_at_every_object_level() {
    for (side, document) in documents() {
        let mut paths = vec![String::new()];
        members(&document, "", &mut paths);
        for path in paths {
            if !document.pointer(&path).unwrap().is_object() {
                continue;
            }
            let mut changed = document.clone();
            changed.pointer_mut(&path).unwrap()["unexpected"] = json!(true);
            refuse_wire(side, &serde_json::to_vec(&changed).unwrap());
        }
    }
}

fn declaration_order_array(document: &Value, path: &str) -> Value {
    let fields = match path {
        "" if document.get("readback").is_some() =>
            "schema_version passed unknown_effect evidence readback",
        "" => "schema_version passed unknown_effect evidence",
        "/evidence" => "source target ref_name published api_actor_id git_actor_id source_only source_unchanged controls_unchanged identity_preserved defaults_preserved owned_cleanup remote_verified",
        "/evidence/source" => "repo commit tree",
        "/evidence/published" => "commit tree",
        "/readback" => "path sha256 byte_len",
        _ => panic!("unexpected object boundary: {path}"),
    };
    let object = document.pointer(path).unwrap();
    Value::Array(
        fields
            .split_whitespace()
            .map(|key| object[key].clone())
            .collect(),
    )
}

// Deliberately repin malformed readback bytes without changing the stdout evidence.
fn malformed_fixture(side: bool, raw: &[u8]) -> (Expected, Vec<u8>, Vec<u8>) {
    let (expected, artifact) = fixture();
    let bytes = if side {
        raw.to_vec()
    } else {
        serde_json::to_vec(&artifact).unwrap()
    };
    let stdout = if side {
        serde_json::to_vec(&output(&expected, &artifact, &bytes)).unwrap()
    } else {
        raw.to_vec()
    };
    (expected, stdout, bytes)
}

#[test]
fn populated_declaration_order_arrays_are_refused_at_every_object_boundary() {
    let mut accepted = Vec::new();
    for (side, document) in documents() {
        for path in [
            "",
            "/evidence",
            "/evidence/source",
            "/evidence/published",
            "/readback",
        ] {
            if side && path == "/readback" {
                continue;
            }
            let mut changed = document.clone();
            *changed.pointer_mut(path).unwrap() = declaration_order_array(&document, path);
            let (expected, stdout, readback) =
                malformed_fixture(side, &serde_json::to_vec(&changed).unwrap());
            if verify(&stdout, &readback, &expected).is_ok() {
                accepted.push(format!("readback={side}, boundary={path:?}"));
            }
        }
    }
    assert!(
        accepted.is_empty(),
        "populated arrays accepted where objects required: {accepted:?}"
    );
}

#[test]
fn duplicate_object_array_keys_are_refused_in_either_order() {
    for (side, document) in documents() {
        for path in [
            "/evidence",
            "/evidence/source",
            "/evidence/published",
            "/readback",
        ] {
            if side && path == "/readback" {
                continue;
            }
            let (_, key) = path.rsplit_once('/').unwrap();
            let object = document.pointer(path).unwrap();
            let array = declaration_order_array(&document, path);
            let entry = format!("\"{key}\":{object}");
            for values in [
                format!("{array},\"{key}\":{object}"),
                format!("{object},\"{key}\":{array}"),
            ] {
                let raw = document
                    .to_string()
                    .replacen(&entry, &format!("\"{key}\":{values}"), 1);
                let (expected, stdout, readback) = malformed_fixture(side, raw.as_bytes());
                assert!(
                    verify(&stdout, &readback, &expected).is_err(),
                    "readback={side}: {raw}"
                );
            }
        }
    }
}

#[test]
fn malformed_trailing_multiple_and_nonfinite_json_are_refused() {
    for (side, document) in documents() {
        for raw in ["", "null", "[]", "{}", "NaN", "{", "true"] {
            refuse_wire(side, raw.as_bytes());
        }
        refuse_wire(side, b"\xff");
        for suffix in ["{}", "null", "garbage", "\0"] {
            refuse_wire(side, format!("{document}{suffix}").as_bytes());
        }
        let numbers = "NaN Infinity 1e999 292583889.0 -1 18446744073709551616 \"292583889\"";
        for number in numbers.split_whitespace() {
            let raw = document.to_string().replacen("292583889", number, 1);
            refuse_wire(side, raw.as_bytes());
        }
    }
}

#[test]
fn result_and_readback_headers_must_claim_success_without_unknown_effect() {
    let (_, artifact) = fixture();
    let cases = json!([
        ["schema_version", 2],
        ["passed", false],
        ["unknown_effect", true]
    ]);
    for case in cases.as_array().unwrap() {
        let mut changed = artifact.clone();
        changed[case[0].as_str().unwrap()] = case[1].clone();
        refuse(&changed);
        refuse_wire(true, &serde_json::to_vec(&changed).unwrap());
    }
}

#[test]
fn exact_controller_source_target_ref_and_actor_identity_are_required() {
    let (_, artifact) = fixture();
    let cases = json!([
        ["source/repo", "relative"],
        ["source/repo", "C:/foreign/source"],
        ["source/commit", "d".repeat(40)],
        ["source/tree", "d".repeat(40)],
        ["target", "someone/project"],
        ["target", "zoey-bots/other"],
        ["ref_name", "refs/tags/release/native"],
        ["ref_name", "refs/heads/other"],
        ["api_actor_id", 292583888u64],
        ["git_actor_id", 292583888u64]
    ]);
    for case in cases.as_array().unwrap() {
        let mut changed = artifact.clone();
        let path = format!("/evidence/{}", case[0].as_str().unwrap());
        *changed.pointer_mut(&path).unwrap() = case[1].clone();
        refuse(&changed);
    }
}

#[test]
fn all_hashes_are_lowercase_fixed_width_and_published_tree_matches_source() {
    let (_, artifact) = fixture();
    let fields = "source/commit source/tree published/commit published/tree";
    let bad = json!([
        "",
        "A".repeat(40),
        "g".repeat(40),
        "a".repeat(39),
        "a".repeat(41),
        format!("sha1:{}", "a".repeat(40))
    ]);
    for field in fields.split_whitespace() {
        for value in bad.as_array().unwrap() {
            let mut changed = artifact.clone();
            *changed.pointer_mut(&format!("/evidence/{field}")).unwrap() = value.clone();
            refuse(&changed);
        }
    }
    let mut changed = artifact;
    changed["evidence"]["published"]["tree"] = json!("d".repeat(40));
    refuse(&changed);
}

#[test]
fn every_trusted_mechanical_claim_is_mandatory_true() {
    let (_, artifact) = fixture();
    for (field, value) in artifact["evidence"].as_object().unwrap() {
        if value != &json!(true) {
            continue;
        }
        let mut changed = artifact.clone();
        changed["evidence"][field] = json!(false);
        refuse(&changed);
    }
}

#[test]
fn pin_path_digest_and_byte_count_must_match_exact_supplied_bytes() {
    let (expected, artifact) = fixture();
    let bytes = serde_json::to_vec(&artifact).unwrap();
    let good = output(&expected, &artifact, &bytes);
    let prefix = format!("sha256:{}", good["readback"]["sha256"].as_str().unwrap());
    let cases = json!([
        ["path", "relative"],
        ["path", expected.readback_path.with_file_name("other")],
        ["sha256", "0".repeat(64)],
        ["sha256", "A".repeat(64)],
        ["sha256", "g".repeat(64)],
        ["sha256", "a".repeat(63)],
        ["sha256", prefix],
        ["byte_len", bytes.len() + 1],
        ["byte_len", 1024 * 1024 + 1]
    ]);
    for case in cases.as_array().unwrap() {
        let mut changed = good.clone();
        changed["readback"][case[0].as_str().unwrap()] = case[1].clone();
        refuse_wire(false, &serde_json::to_vec(&changed).unwrap());
    }
    let mut changed = bytes.clone();
    changed.push(b' ');
    assert!(verify(&serde_json::to_vec(&good).unwrap(), &changed, &expected).is_err());
}

#[test]
fn independently_valid_but_different_pinned_evidence_is_refused() {
    let (expected, artifact) = fixture();
    let mut other = artifact.clone();
    other["evidence"]["published"]["commit"] = json!("d".repeat(40));
    let bytes = serde_json::to_vec(&other).unwrap();
    let result = output(&expected, &artifact, &bytes);
    assert!(verify(&serde_json::to_vec(&result).unwrap(), &bytes, &expected).is_err());
}

#[test]
fn byte_caps_are_inclusive_and_overflow_is_refused() {
    let (expected, artifact) = fixture();
    for count in [1024 * 1024, 1024 * 1024 + 1] {
        let mut bytes = serde_json::to_vec(&artifact).unwrap();
        bytes.resize(count, b' ');
        let result = output(&expected, &artifact, &bytes);
        let mut stdout = serde_json::to_vec(&result).unwrap();
        stdout.resize(64 * 1024, b' ');
        assert_eq!(
            verify(&stdout, &bytes, &expected).is_ok(),
            count == 1024 * 1024
        );
        stdout.push(b' ');
        assert!(verify(&stdout, &bytes, &expected).is_err());
    }
}

#[test]
fn invalid_controller_expectations_do_not_admit_matching_helper_echoes() {
    let cases = json!([
        ["repo", "relative"],
        ["commit", "A"],
        ["tree", "g"],
        ["target", "someone/project"],
        ["target", "zoey-bots/"],
        ["target", "zoey-bots/../project"],
        ["ref", "refs/tags/main"],
        ["ref", "refs/heads/"],
        ["ref", "refs/heads/x..y"],
        ["readback", "relative"]
    ]);
    for case in cases.as_array().unwrap() {
        let (mut expected, mut artifact) = fixture();
        let value = case[1].as_str().unwrap();
        match case[0].as_str().unwrap() {
            "repo" => expected.source.repo = value.into(),
            "commit" => expected.source.commit = value.into(),
            "tree" => expected.source.tree = value.into(),
            "target" => expected.target = value.into(),
            "ref" => expected.ref_name = value.into(),
            _ => expected.readback_path = value.into(),
        }
        artifact["evidence"]["source"] = serde_json::to_value(&expected.source).unwrap();
        artifact["evidence"]["published"]["tree"] = json!(expected.source.tree);
        artifact["evidence"]["target"] = json!(expected.target);
        artifact["evidence"]["ref_name"] = json!(expected.ref_name);
        let bytes = serde_json::to_vec(&artifact).unwrap();
        let result = output(&expected, &artifact, &bytes);
        assert!(verify(&serde_json::to_vec(&result).unwrap(), &bytes, &expected).is_err());
    }
}

#[test]
fn path_spellings_are_not_normalized_when_comparing_echoes() {
    let (expected, mut artifact) = fixture();
    let root = expected.source.repo.parent().unwrap();
    artifact["evidence"]["source"]["repo"] = json!(format!("{}/./source", root.display()));
    refuse(&artifact);
    let (expected, artifact) = fixture();
    let bytes = serde_json::to_vec(&artifact).unwrap();
    let mut result = output(&expected, &artifact, &bytes);
    let parent = expected.readback_path.parent().unwrap().display();
    result["readback"]["path"] = json!(format!("{parent}/./readback.json"));
    refuse_wire(false, &serde_json::to_vec(&result).unwrap());
}
