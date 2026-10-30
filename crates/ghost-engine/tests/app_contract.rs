use ghost_engine::workflow::app_contract::{compile, publish_new};
use ghost_engine::{
    slice::{acceptance::AcceptanceGate, intake, specparse},
    workflow::Plan,
};
use serde_json::{json, Value};
mod app_contract_support;
use app_contract_support::{digest, inputs};

fn mutated_inputs(
    target: &str,
    edit: impl FnOnce(&mut Value),
) -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    let (original, mut contract, mut proposal, mut bindings) = inputs();
    let bytes = match target {
        "contract" => &mut contract,
        "proposal" => &mut proposal,
        _ => &mut bindings,
    };
    let mut value: Value = serde_json::from_slice(bytes).unwrap();
    edit(&mut value);
    *bytes = serde_json::to_vec(&value).unwrap();
    if target != "bindings" {
        let mut approved: Value = serde_json::from_slice(&bindings).unwrap();
        approved["contract_sha256"] = json!(digest(&contract));
        approved["proposal_sha256"] = json!(digest(&proposal));
        bindings = serde_json::to_vec(&approved).unwrap();
    }
    (original, contract, proposal, bindings)
}

#[test]
fn undecorated_requirements_keep_native_intake_refusals() {
    for text in [
        "Make it better",
        "Improve UX!",
        "Improve performance",
        "Make the dashboard better",
        "Make it user friendly?",
    ] {
        let (o, c, p, b) =
            mutated_inputs("contract", |v| v["requirements"][0]["text"] = json!(text));
        assert!(
            compile(&o, &c, &p, &b).is_err(),
            "accepted native-refused criterion: {text}"
        );
    }
    let (o, c, p, b) = mutated_inputs("contract", |v| {
        v["requirements"][0]["text"] =
            json!("Improve UX by showing the last error on 375px screens")
    });
    assert!(compile(&o, &c, &p, &b).is_ok());
}

#[test]
fn uncovered_requirements_are_refused() {
    let (o, c, p, b) = mutated_inputs("contract", |v| {
        v["requirements"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"R2","text":"Missing coverage"}))
    });
    assert!(compile(&o, &c, &p, &b).is_err());
}

#[test]
fn proposal_commands_cannot_acquire_operator_authority() {
    let (o, c, p, b) = mutated_inputs("proposal", |v| {
        v["tasks"][0]["command"] = json!("echo escaped")
    });
    assert!(compile(&o, &c, &p, &b).is_err());
}

#[test]
fn contract_and_proposal_and_request_digest_drift_are_refused() {
    let (o, c, p, b) = inputs();
    for (oo, cc, pp) in [
        (b"changed".to_vec(), c.clone(), p.clone()),
        (o.clone(), [c.clone(), b" ".to_vec()].concat(), p.clone()),
        (o.clone(), c.clone(), [p.clone(), b" ".to_vec()].concat()),
    ] {
        assert!(compile(&oo, &cc, &pp, &b).is_err());
    }
}

#[test]
fn cycles_and_missing_dependencies_are_refused() {
    for dep in ["app", "absent"] {
        let (o, c, p, b) =
            mutated_inputs("proposal", |v| v["tasks"][0]["depends_on"] = json!([dep]));
        assert!(compile(&o, &c, &p, &b).is_err());
    }
}

#[test]
fn ownership_aliases_and_file_directory_conflicts_are_refused() {
    for owners in [
        json!(["src/", "SRC/file.py"]),
        json!(["app.py", "APP.py"]),
        json!(["src", "src/app.py"]),
        json!(["../app.py"]),
        json!([".git/config"]),
        json!(["AUX.txt"]),
        json!(["file."]),
    ] {
        let (o, c, p, b) = mutated_inputs("proposal", |v| v["tasks"][0]["owns"] = owners);
        assert!(compile(&o, &c, &p, &b).is_err());
    }
}

#[test]
fn unsupported_profile_and_unknown_bindings_and_unbound_checks_are_refused() {
    for target in ["contract", "bindings"] {
        let (o, c, p, b) = mutated_inputs(target, |v| v["unknown"] = json!(true));
        assert!(compile(&o, &c, &p, &b).is_err());
    }
    let (o, c, p, b) = mutated_inputs("contract", |v| v["profile"] = json!("unapproved"));
    assert!(compile(&o, &c, &p, &b).is_err());
    let (o, c, p, b) = mutated_inputs("bindings", |v| v["requirements"] = json!([]));
    assert!(compile(&o, &c, &p, &b).is_err());
}

#[test]
fn publication_collision_preserves_existing_bytes() {
    let (o, c, p, b) = inputs();
    let bundle = compile(&o, &c, &p, &b).unwrap();
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("accepted.json"), b"foreign").unwrap();
    assert!(publish_new(&bundle, root.path(), "accepted", &"a".repeat(40)).is_err());
    assert_eq!(
        std::fs::read(root.path().join("accepted.json")).unwrap(),
        b"foreign"
    );
    assert!(!root.path().join(".accepted.inputs").exists());
}

#[test]
fn duplicate_fields_and_oversized_inputs_are_refused() {
    let (o, c, p, b) = inputs();
    let duplicate = [b"{\"schema_version\":1,".as_slice(), &c[1..]].concat();
    let mut approved: Value = serde_json::from_slice(&b).unwrap();
    approved["contract_sha256"] = json!(digest(&duplicate));
    let rebound = serde_json::to_vec(&approved).unwrap();
    assert!(compile(&o, &duplicate, &p, &rebound)
        .err()
        .unwrap()
        .to_string()
        .contains("duplicate field"));
    assert!(compile(&vec![b'x'; 128 * 1024 + 1], &c, &p, &b)
        .err()
        .unwrap()
        .to_string()
        .contains("131072"));
    assert!(compile(&[0xff], &c, &p, &b)
        .err()
        .unwrap()
        .to_string()
        .contains("UTF-8"));
}

#[test]
fn duplicate_bindings_and_repeated_requirement_assignments_are_refused() {
    let (o, c, p, b) = mutated_inputs("bindings", |v| {
        let duplicate = v["requirements"][0].clone();
        v["requirements"].as_array_mut().unwrap().push(duplicate);
    });
    assert!(compile(&o, &c, &p, &b).is_err());
    let (o, c, p, b) = mutated_inputs("proposal", |v| {
        v["tasks"][0]["requirement_ids"] = json!(["R1", "R1"])
    });
    assert!(compile(&o, &c, &p, &b).is_err());
}

#[test]
fn backing_directory_collision_and_invalid_base_never_publish_a_plan() {
    let (o, c, p, b) = inputs();
    let bundle = compile(&o, &c, &p, &b).unwrap();
    let root = tempfile::tempdir().unwrap();
    assert!(publish_new(&bundle, root.path(), "invalid", "HEAD").is_err());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    let backing = root.path().join(".accepted.inputs");
    std::fs::create_dir(&backing).unwrap();
    std::fs::write(backing.join("foreign.txt"), b"foreign").unwrap();
    assert!(publish_new(&bundle, root.path(), "accepted", &"a".repeat(40)).is_err());
    assert_eq!(
        std::fs::read(backing.join("foreign.txt")).unwrap(),
        b"foreign"
    );
    assert!(!root.path().join("accepted.json").exists());
}

#[test]
fn every_task_requires_an_approved_requirement_before_materialization() {
    let (o, c, p, b) = inputs();
    let mut proposal: Value = serde_json::from_slice(&p).unwrap();
    proposal["tasks"].as_array_mut().unwrap().push(json!({
        "id":"orphan","goal":"Unbound extra task","depends_on":[],
        "requirement_ids":[],"owns":["orphan.py"]
    }));
    let proposal = serde_json::to_vec(&proposal).unwrap();
    let mut bindings: Value = serde_json::from_slice(&b).unwrap();
    bindings["proposal_sha256"] = json!(digest(&proposal));
    bindings["tasks"].as_array_mut().unwrap().push(json!({
        "task_id":"orphan","test_command":"python orphan-check.py"
    }));
    let bindings = serde_json::to_vec(&bindings).unwrap();
    assert!(compile(&o, &c, &proposal, &bindings).is_err());
}

#[test]
fn compiled_approved_contract_is_native_loadable_and_preserves_request_data() {
    let (original, contract, proposal, bindings) = inputs();
    let bundle = compile(&original, &contract, &proposal, &bindings).unwrap();
    let root = tempfile::tempdir().unwrap();
    let path = publish_new(&bundle, root.path(), "accepted", &"a".repeat(40)).unwrap();
    let plan = Plan::load(&path).unwrap();
    assert_eq!(plan.nodes.len(), 1);
    assert_eq!(plan.final_command, "python final.py");
    let spec = specparse::parse(&plan.nodes[0].spec).unwrap();
    assert!(!intake::validate(&spec).blocked());
    AcceptanceGate::freeze(&plan.nodes[0].spec, &spec, &"a".repeat(40)).unwrap();
    assert_eq!(
        spec.acceptance_criteria,
        ["R1: Tasks persist after restart"]
    );
    let encoded = spec
        .constraints
        .iter()
        .find_map(|s| s.strip_prefix("Original request JSON: "))
        .unwrap();
    let decoded: String = serde_json::from_str(encoded).unwrap();
    assert_eq!(decoded.as_bytes(), original);
    assert_eq!(
        std::fs::read(root.path().join(".accepted.inputs/original-request.txt")).unwrap(),
        original
    );
    assert_eq!(
        std::fs::read(root.path().join(".accepted.inputs/contract.json")).unwrap(),
        contract
    );
    let mapping: Value = serde_json::from_slice(
        &std::fs::read(root.path().join(".accepted.inputs/mapping.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(mapping[0]["requirement_id"], "R1");
    assert_eq!(mapping[0]["criterion_id"], "criterion-1");
    assert!(!root.path().join("state.json").exists());
}

#[test]
fn aggregate_emission_overflow_is_refused_for_correctly_pinned_inputs() {
    let (_, c, p, b) = inputs();
    let original = vec![b'x'; 96 * 1024];
    let mut contract: Value = serde_json::from_slice(&c).unwrap();
    let mut proposal: Value = serde_json::from_slice(&p).unwrap();
    let mut bindings: Value = serde_json::from_slice(&b).unwrap();
    contract["original_request_sha256"] = json!(digest(&original));
    contract["requirements"] = json!((0..64)
        .map(|i| json!({"id":format!("R{i}"),"text":format!("Approved requirement {i}")}))
        .collect::<Vec<_>>());
    proposal["tasks"] = json!((0..64)
        .map(|i| json!({
            "id":format!("task{i}"),"goal":"Implement the approved requirement",
            "depends_on":[],"requirement_ids":[format!("R{i}")],"owns":[format!("task{i}.py")]
        }))
        .collect::<Vec<_>>());
    bindings["requirements"] = json!((0..64).map(|i| json!({
        "requirement_id":format!("R{i}"),"evaluator_id":format!("checker{i}"),"command":"python check.py"
    })).collect::<Vec<_>>());
    bindings["tasks"] = json!((0..64)
        .map(|i| json!({
            "task_id":format!("task{i}"),"test_command":"python regression.py"
        }))
        .collect::<Vec<_>>());
    let contract = serde_json::to_vec(&contract).unwrap();
    let proposal = serde_json::to_vec(&proposal).unwrap();
    bindings["contract_sha256"] = json!(digest(&contract));
    bindings["proposal_sha256"] = json!(digest(&proposal));
    let bindings = serde_json::to_vec(&bindings).unwrap();
    for document in [&original, &contract, &proposal, &bindings] {
        assert!(document.len() <= 128 * 1024);
    }
    let error = compile(&original, &contract, &proposal, &bindings)
        .err()
        .unwrap();
    assert!(error
        .to_string()
        .contains("compiled app bundle exceeds native input bounds"));
}
