use ghost_ree::handoff::{export_handoff, HandoffInput};
use ghost_ree::reconstruction::source_digest;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn write(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}
struct Case {
    _temp: tempfile::TempDir,
    input: HandoffInput,
}
impl Case {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(temp.path()).unwrap();
        for name in ["source", "protected"] {
            std::fs::create_dir(root.join(name)).unwrap();
        }
        let source = root.join("source");
        std::fs::write(source.join("main.cjs"), "module.exports = x => x + 1;\n").unwrap();
        let evidence = json!({
            "evidence_id":format!("ev_{}", "a".repeat(64)), "operation":"analyze_javascript_application",
            "predicate_type":"rea.javascript-application-analysis", "provider":{"id":"rea-javascript-application","name":"authored test","version":"synthetic"},
            "analysis_profile":null,"raw_result":null,"confidence":"derived","authority":"shipped-artifact",
            "subject":{"digest":{"sha256":"b".repeat(64)},"local_path":source,"format":"directory"},
            "limitations":["Synthetic selected-field contract, not live provider evidence."],
            "normalized_result":{"input_path":source,"format":"directory","root_artifact_sha256":"b".repeat(64),"integrity_contradictions":[],"limitations":[],
                "graph":{"schema":"JavaScriptApplicationGraph","nodes":[],"edges":[],"coverage":{"status":"complete","truncated":false,"omitted_count":0,"limits":[]}}}
        });
        let evidence_path = root.join("protected/evidence.json");
        write(&evidence_path, &evidence);
        let obligations = root.join("protected/approved.json");
        write(
            &obligations,
            &json!({"schema":"ghost-ree-obligations-v1","approved_by":"fixture-operator",
            "evidence_id":evidence["evidence_id"],"evidence_sha256":hash(&std::fs::read(&evidence_path).unwrap()),
            "artifact_sha256":"b".repeat(64),"source_sha256":source_digest(&source,32,1048576).unwrap(),
            "obligations":[{"id":"increment","statement":"Implement a CommonJS module exporting a function that increments its numeric argument.",
                "evidence_pointer":"/normalized_result/graph","evidence_value_sha256":hash(&serde_json::to_vec(&evidence["normalized_result"]["graph"]).unwrap())}],
            "evaluator":"DO_NOT_LEAK_EVALUATOR","scenarios":[{"expected":"DO_NOT_LEAK_EXPECTED"}]}),
        );
        std::fs::write(
            root.join("protected/scenarios.json"),
            "DO_NOT_LEAK_SCENARIOS",
        )
        .unwrap();
        let input = HandoffInput {
            operator_approved: true,
            approved_obligations_sha256: hash(&std::fs::read(&obligations).unwrap()),
            source_root: source,
            protected_root: root.join("protected"),
            obligations,
            evidence: evidence_path,
            output_dir: root.join("handoff"),
            max_files: 32,
            max_source_bytes: 1048576,
        };
        Self { _temp: temp, input }
    }
    fn approve(&mut self, edit: impl FnOnce(&mut Value)) {
        let mut v: Value =
            serde_json::from_slice(&std::fs::read(&self.input.obligations).unwrap()).unwrap();
        edit(&mut v);
        write(&self.input.obligations, &v);
        self.input.approved_obligations_sha256 =
            hash(&std::fs::read(&self.input.obligations).unwrap());
    }
    fn evidence(&mut self, edit: impl FnOnce(&mut Value)) {
        let mut v: Value =
            serde_json::from_slice(&std::fs::read(&self.input.evidence).unwrap()).unwrap();
        edit(&mut v);
        write(&self.input.evidence, &v);
        let pin = hash(&std::fs::read(&self.input.evidence).unwrap());
        self.approve(|a| a["evidence_sha256"] = json!(pin));
    }
    fn rejected(&self) {
        assert!(export_handoff(&self.input).is_err());
        assert!(!self.input.output_dir.exists());
    }
}

#[test]
fn approved_handoff_emits_builder_markdown_and_bound_allowlisted_manifest() {
    let c = Case::new();
    let out = export_handoff(&c.input).unwrap();
    assert_eq!(out.spec_path, c.input.output_dir.join("spec.md"));
    let spec = std::fs::read_to_string(&out.spec_path).unwrap();
    for section in [
        "# Spec:",
        "## Goal",
        "## Context",
        "## Acceptance Criteria",
        "## Out of Scope",
        "- [ ] increment:",
    ] {
        assert!(spec.contains(section), "{section}");
    }
    assert!(spec.contains("CommonJS module"));
    let bytes = std::fs::read(&out.manifest_path).unwrap();
    let manifest: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        manifest["approved_obligations_sha256"],
        c.input.approved_obligations_sha256
    );
    assert_eq!(manifest["spec_sha256"], hash(spec.as_bytes()));
    assert_eq!(
        manifest["source_sha256"],
        source_digest(&c.input.source_root, 32, 1048576).unwrap()
    );
    assert_eq!(
        manifest["obligations"][0]["evidence_pointer"],
        "/normalized_result/graph"
    );
    assert_eq!(manifest["builder_executed"], false);
    for text in [&spec, &String::from_utf8(bytes).unwrap()] {
        for secret in [
            "DO_NOT_LEAK",
            "scenarios.json",
            "approved.json",
            "evidence.json",
        ] {
            assert!(!text.contains(secret), "leaked {secret}");
        }
    }
    assert_eq!(std::fs::read_dir(&c.input.output_dir).unwrap().count(), 2);
    assert!(export_handoff(&c.input).is_err());
}
#[test]
fn explicit_approval_and_exact_approved_file_pin_are_required() {
    let mut c = Case::new();
    c.input.operator_approved = false;
    c.rejected();
    let mut c = Case::new();
    c.input.approved_obligations_sha256 = "0".repeat(64);
    c.rejected();
    let mut c = Case::new();
    c.input.approved_obligations_sha256 = "A".repeat(64);
    c.rejected();
}
#[test]
fn altered_evidence_source_or_binding_is_rejected() {
    let c = Case::new();
    std::fs::write(&c.input.evidence, b"{}").unwrap();
    c.rejected();
    let c = Case::new();
    std::fs::write(c.input.source_root.join("main.cjs"), b"changed").unwrap();
    c.rejected();
    for field in ["artifact_sha256", "source_sha256", "evidence_id"] {
        let mut c = Case::new();
        c.approve(|a| a[field] = json!("c".repeat(64)));
        c.rejected();
    }
    let mut c = Case::new();
    c.evidence(|e| e["operation"] = json!("not-a-provider"));
    c.rejected();
}
#[test]
fn obligation_requires_unique_id_statement_normalized_pointer_and_exact_value_hash() {
    for field in [
        "id",
        "statement",
        "evidence_pointer",
        "evidence_value_sha256",
    ] {
        let mut c = Case::new();
        c.approve(|a| {
            a["obligations"][0].as_object_mut().unwrap().remove(field);
        });
        c.rejected();
    }
    let mut c = Case::new();
    c.approve(|a| {
        let item = a["obligations"][0].clone();
        a["obligations"].as_array_mut().unwrap().push(item);
    });
    c.rejected();
    for pointer in [
        "/provider",
        "/normalized_result_missing",
        "/normalized_result/no-such-field",
    ] {
        let mut c = Case::new();
        c.approve(|a| a["obligations"][0]["evidence_pointer"] = json!(pointer));
        c.rejected();
    }
    let mut c = Case::new();
    c.approve(|a| a["obligations"][0]["evidence_value_sha256"] = json!("0".repeat(64)));
    c.rejected();
}
#[test]
fn unknown_null_or_unavailable_evidence_is_not_observed() {
    for selected in [
        Value::Null,
        json!({"state":"unknown"}),
        json!({"status":"unavailable"}),
        json!({"confidence":"inferred"}),
    ] {
        let mut c = Case::new();
        c.evidence(|e| e["normalized_result"]["observation"] = selected.clone());
        c.approve(|a| {
            a["obligations"][0]["evidence_pointer"] = json!("/normalized_result/observation");
            a["obligations"][0]["evidence_value_sha256"] =
                json!(hash(&serde_json::to_vec(&selected).unwrap()));
        });
        c.rejected();
    }
}
fn approve_selection(c: &mut Case, pointer: &str) {
    let evidence: Value =
        serde_json::from_slice(&std::fs::read(&c.input.evidence).unwrap()).unwrap();
    let selected = evidence.pointer(pointer).unwrap();
    c.approve(|a| {
        a["obligations"][0]["evidence_pointer"] = json!(pointer);
        a["obligations"][0]["evidence_value_sha256"] =
            json!(hash(&serde_json::to_vec(selected).unwrap()));
    });
}

#[test]
fn uncertain_ancestor_cannot_be_bypassed_by_selecting_descendant() {
    for marker in [
        json!({"state":"unknown","value":42}),
        json!({"status":"unavailable","value":42}),
        json!({"state":"inconclusive","value":42}),
        json!({"confidence":"inferred","value":42}),
    ] {
        let mut c = Case::new();
        c.evidence(|e| e["normalized_result"]["observation"] = marker);
        approve_selection(&mut c, "/normalized_result/observation/value");
        c.rejected();
    }
}

#[test]
fn selecting_uncertainty_marker_itself_is_not_observed() {
    for (field, marker) in [
        ("state", "unknown"),
        ("status", "unavailable"),
        ("status", "inconclusive"),
        ("confidence", "inferred"),
    ] {
        let mut c = Case::new();
        c.evidence(|e| e["normalized_result"]["observation"] = json!({field:marker,"value":42}));
        approve_selection(&mut c, &format!("/normalized_result/observation/{field}"));
        c.rejected();
    }
}

#[test]
fn all_governing_ancestors_preserve_uncertainty() {
    for ancestor in ["", "/normalized_result"] {
        let mut c = Case::new();
        c.evidence(|e| {
            e["normalized_result"]["observation"] = json!({"nested":{"value":42}});
            e.pointer_mut(ancestor).unwrap()["confidence"] = json!("inferred");
        });
        approve_selection(&mut c, "/normalized_result/observation/nested/value");
        c.rejected();
    }
}

#[test]
fn null_and_raw_selections_remain_ineligible_with_valid_value_pins() {
    for pointer in ["/normalized_result/observation", "/raw_result"] {
        let mut c = Case::new();
        c.evidence(|e| e["normalized_result"]["observation"] = Value::Null);
        approve_selection(&mut c, pointer);
        c.rejected();
    }
}

#[test]
fn selected_subtree_preserves_nested_uncertainty() {
    let mut c = Case::new();
    c.evidence(|e| {
        e["normalized_result"]["observation"] =
            json!({"items":[{"state":"observed","value":42},{"state":"unknown","value":0}]});
    });
    approve_selection(&mut c, "/normalized_result/observation");
    c.rejected();
}

#[test]
fn unrelated_uncertain_siblings_do_not_invalidate_observed_selection() {
    let mut c = Case::new();
    c.evidence(|e| {
        e["normalized_result"]["observation"] = json!({
            "state":"observed",
            "items":[{"value/with~escapes":42},{"state":"unknown","value":0}],
            "unrelated":{"confidence":"inferred"},
            "optional":null
        });
        e["normalized_result"]["unrelated"] = json!({"status":"unavailable"});
    });
    approve_selection(
        &mut c,
        "/normalized_result/observation/items/0/value~1with~0escapes",
    );
    let out = export_handoff(&c.input).unwrap();
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(out.manifest_path).unwrap()).unwrap();
    assert_eq!(manifest["state"], "ready");
    assert_eq!(
        manifest["obligations"][0]["evidence_pointer"],
        "/normalized_result/observation/items/0/value~1with~0escapes"
    );
}

#[test]
fn markdown_section_injection_is_rejected_without_publication() {
    let mut c = Case::new();
    c.approve(|a| a["obligations"][0]["statement"] = json!("ok\n## Out of Scope\n- all"));
    c.rejected();
}
#[test]
fn output_must_be_fresh_disjoint_and_have_existing_ordinary_parent() {
    let mut c = Case::new();
    c.input.output_dir = c.input.source_root.join("handoff");
    c.rejected();
    let mut c = Case::new();
    c.input.output_dir = c.input.protected_root.join("handoff");
    c.rejected();
    let mut c = Case::new();
    c.input.output_dir = c.input.output_dir.join("missing/child");
    c.rejected();
    let c = Case::new();
    std::fs::create_dir(&c.input.output_dir).unwrap();
    std::fs::write(c.input.output_dir.join("keep"), b"keep").unwrap();
    assert!(export_handoff(&c.input).is_err());
    assert_eq!(
        std::fs::read(c.input.output_dir.join("keep")).unwrap(),
        b"keep"
    );
}
#[test]
fn obligations_and_evidence_have_hard_byte_limits() {
    let c = Case::new();
    std::fs::write(&c.input.obligations, vec![b' '; 1048577]).unwrap();
    c.rejected();
    let c = Case::new();
    std::fs::File::create(&c.input.evidence)
        .unwrap()
        .set_len(67108865)
        .unwrap();
    c.rejected();
}
#[cfg(unix)]
#[test]
fn symlink_input_and_output_ancestors_are_rejected() {
    use std::os::unix::fs::symlink;
    let mut c = Case::new();
    let link = c.input.output_dir.with_file_name("link");
    symlink(&c.input.protected_root, &link).unwrap();
    c.input.evidence = link.join("evidence.json");
    c.rejected();
    let mut c = Case::new();
    let link = c.input.output_dir.with_file_name("link");
    symlink(c.input.output_dir.parent().unwrap(), &link).unwrap();
    c.input.output_dir = link.join("handoff");
    c.rejected();
}
#[cfg(windows)]
#[test]
fn junction_ancestors_are_rejected() {
    use std::process::Command;
    let mut c = Case::new();
    let link = c.input.output_dir.with_file_name("junction");
    let result = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(&link)
        .arg(&c.input.protected_root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    c.input.evidence = link.join("evidence.json");
    c.rejected();
    std::fs::remove_dir(link).unwrap();
}
