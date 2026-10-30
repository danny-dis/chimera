mod app_contract_support;
use app_contract_support::{digest, inputs};
use ghost_engine::{
    slice::{acceptance::AcceptanceGate, specparse},
    workflow::{
        app_contract::{compile, publish_new},
        Plan,
    },
};
use serde_json::{json, Value};

type Inputs = (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>);

fn approved(original: Vec<u8>, contract: Value, proposal: Value, mut bindings: Value) -> Inputs {
    let contract = serde_json::to_vec(&contract).unwrap();
    let proposal = serde_json::to_vec(&proposal).unwrap();
    bindings["contract_sha256"] = json!(digest(&contract));
    bindings["proposal_sha256"] = json!(digest(&proposal));
    (
        original,
        contract,
        proposal,
        serde_json::to_vec(&bindings).unwrap(),
    )
}

fn documents() -> (Vec<u8>, Value, Value, Value) {
    let (o, c, p, b) = inputs();
    (
        o,
        serde_json::from_slice(&c).unwrap(),
        serde_json::from_slice(&p).unwrap(),
        serde_json::from_slice(&b).unwrap(),
    )
}

fn two_tasks() -> (Vec<u8>, Value, Value, Value) {
    let (o, mut c, mut p, mut b) = documents();
    for i in [2, 3] {
        c["requirements"].as_array_mut().unwrap().push(json!({
            "id":format!("R{i}"),"text":format!("Approved observable outcome {i}")
        }));
        b["requirements"].as_array_mut().unwrap().push(json!({
            "requirement_id":format!("R{i}"),"evaluator_id":format!("checker{i}"),"command":format!("python check{i}.py")
        }));
    }
    p["tasks"][0]["requirement_ids"] = json!(["R2", "R1"]);
    p["tasks"][0]["owns"] = json!(["src/"]);
    p["tasks"].as_array_mut().unwrap().push(json!({
        "id":"ui","goal":"Show the saved tasks","depends_on":["app"],
        "requirement_ids":["R3"],"owns":["ui.py"]
    }));
    b["tasks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"task_id":"ui","test_command":"python ui-regression.py"}));
    (o, c, p, b)
}

#[test]
fn native_roundtrip_preserves_distinct_goals_context_and_ordered_mapping() {
    let (o, c, p, b) = two_tasks();
    let expected_contract = c.clone();
    let (o, c, p, b) = approved(o, c, p, b);
    let bundle = compile(&o, &c, &p, &b).unwrap();
    let root = tempfile::tempdir().unwrap();
    let path = publish_new(&bundle, root.path(), "roundtrip", &"a".repeat(40)).unwrap();
    let plan = Plan::load(&path).unwrap();
    assert_eq!(plan.nodes.len(), 2);
    assert_eq!(plan.nodes[1].depends_on, ["app"]);
    assert_eq!(plan.nodes[1].test_command, "python ui-regression.py");
    let expected = [
        vec![
            "R2: Approved observable outcome 2",
            "R1: Tasks persist after restart",
        ],
        vec!["R3: Approved observable outcome 3"],
    ];
    for (i, node) in plan.nodes.iter().enumerate() {
        let spec = specparse::parse(&node.spec).unwrap();
        AcceptanceGate::freeze(&node.spec, &spec, &"a".repeat(40)).unwrap();
        assert_eq!(spec.acceptance_criteria, expected[i]);
        assert!(spec.description.contains(if i == 0 {
            "Implement the approved app"
        } else {
            "Show the saved tasks"
        }));
        let encoded = spec
            .constraints
            .iter()
            .find_map(|s| s.strip_prefix("Approved contract JSON: "))
            .unwrap();
        let decoded: String = serde_json::from_str(encoded).unwrap();
        assert_eq!(decoded.as_bytes(), c);
        let effective: Value = serde_json::from_str(&decoded).unwrap();
        assert_eq!(effective["goal"], expected_contract["goal"]);
        assert_eq!(effective["assumptions"], json!(["Loopback only"]));
        assert_eq!(effective["non_goals"], json!(["Cloud deployment"]));
    }
    let mapping: Value = serde_json::from_slice(
        &std::fs::read(root.path().join(".roundtrip.inputs/mapping.json")).unwrap(),
    )
    .unwrap();
    for (i, (requirement, task, criterion, evaluator)) in [
        ("R2", "app", "criterion-1", "checker2"),
        ("R1", "app", "criterion-2", "external-v1"),
        ("R3", "ui", "criterion-1", "checker3"),
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(mapping[i]["requirement_id"], *requirement);
        assert_eq!(mapping[i]["task_id"], *task);
        assert_eq!(mapping[i]["criterion_id"], *criterion);
        assert_eq!(mapping[i]["evaluator_id"], *evaluator);
    }
}

#[test]
fn serial_dependencies_do_not_exempt_global_ownership_or_duplicate_edges() {
    for duplicate_edge in [false, true] {
        let (o, c, mut p, b) = two_tasks();
        if duplicate_edge {
            p["tasks"][1]["depends_on"] = json!(["app", "app"]);
        } else {
            p["tasks"][1]["owns"] = json!(["SRC/ui.py"]);
        }
        let (o, c, p, b) = approved(o, c, p, b);
        let error = compile(&o, &c, &p, &b).err().unwrap().to_string();
        assert!(error.contains(if duplicate_edge {
            "duplicate dependency"
        } else {
            "ownership paths overlap"
        }));
    }
}

#[test]
fn requirement_count_includes_valid_maximum_and_refuses_both_outer_edges() {
    for count in [0, 256, 257] {
        let (o, mut c, mut p, mut b) = documents();
        c["requirements"] = json!((0..count)
            .map(
                |i| json!({"id":format!("R{i}"),"text":format!("Approved observable outcome {i}")})
            )
            .collect::<Vec<_>>());
        p["tasks"][0]["requirement_ids"] =
            json!((0..count).map(|i| format!("R{i}")).collect::<Vec<_>>());
        b["requirements"] = json!((0..count).map(|i| json!({"requirement_id":format!("R{i}"),"evaluator_id":"checker","command":"python check.py"})).collect::<Vec<_>>());
        let (o, c, p, b) = approved(o, c, p, b);
        let result = compile(&o, &c, &p, &b);
        if count == 256 {
            assert!(result.is_ok());
        } else {
            assert!(result
                .err()
                .unwrap()
                .to_string()
                .contains("1..256 requirements"));
        }
    }
}

#[test]
fn task_count_refuses_both_outer_edges_before_graph_checks() {
    for count in [0, 65] {
        let (o, c, mut p, b) = documents();
        let task = p["tasks"][0].clone();
        p["tasks"] = json!(vec![task; count]);
        let (o, c, p, b) = approved(o, c, p, b);
        assert!(compile(&o, &c, &p, &b)
            .err()
            .unwrap()
            .to_string()
            .contains("1..64 tasks"));
    }
}
