use super::*;

const LIMITS: &str = r#"{"max_repairs":1,"max_worker_calls":4,"final_timeout_secs":240}"#;
const WIRE: &str = r#"{"node_id":"validate","limits":{"max_repairs":1,"max_worker_calls":4,"final_timeout_secs":240}}"#;

fn policy() -> FinalCorrectionPolicy {
    serde_json::from_str(WIRE).unwrap()
}

fn node(id: &str, dependencies: &[&str], owns: &[&str]) -> Node {
    Node {
        id: id.into(),
        depends_on: dependencies.iter().map(|id| (*id).into()).collect(),
        spec: format!("{id}.md").into(),
        test_command: "fixture check".into(),
        owns: owns.iter().map(|path| (*path).into()).collect(),
    }
}

fn nodes() -> Vec<Node> {
    vec![
        node("backend", &[], &["src/backend.rs"]),
        node("browser", &["backend"], &["web/", "README.md"]),
        node("validate", &["browser"], &["src/backend.rs", "web/", "README.md"]),
    ]
}

fn admitted(policy: &FinalCorrectionPolicy, nodes: &[Node]) -> Result<()> {
    policy.validate_for(nodes, Some(&RepairPolicy { max_repairs: 0 }))
}

#[test]
fn admits_three_node_chain_and_single_final_node() {
    admitted(&policy(), &nodes()).unwrap();
    admitted(&policy(), &[node("validate", &[], &["app.rs"])]).unwrap();
    let graph = nodes();
    admitted(&policy(), &[graph[2].clone(), graph[0].clone(), graph[1].clone()]).unwrap();
}

#[test]
fn admits_folder_prefix_coverage() {
    let mut graph = nodes();
    graph[1].owns = vec!["web/assets/".into(), "README.md".into()];
    graph[2].owns = vec!["src/".into(), "web/".into(), "README.md".into()];
    admitted(&policy(), &graph).unwrap();
}

#[test]
fn rejects_non_exact_call_and_repair_caps() {
    for repairs in [0, 2, 3] {
        let mut value = policy();
        value.limits.max_repairs = repairs;
        assert!(admitted(&value, &nodes()).is_err(), "repairs={repairs}");
    }
    for calls in [0, 1, 3, 5, 65] {
        let mut value = policy();
        value.limits.max_worker_calls = calls;
        assert!(admitted(&value, &nodes()).is_err(), "calls={calls}");
    }
}

#[test]
fn enforces_existing_deadline_bounds() {
    for seconds in [0, 601, u64::MAX] {
        let mut value = policy();
        value.limits.final_timeout_secs = seconds;
        assert!(admitted(&value, &nodes()).is_err(), "seconds={seconds}");
    }
    for seconds in [1, 600] {
        let mut value = policy();
        value.limits.final_timeout_secs = seconds;
        admitted(&value, &nodes()).unwrap();
    }
}

#[test]
fn requires_explicit_zero_global_repairs() {
    assert!(policy().validate_for(&nodes(), None).is_err());
    for repairs in [1, 2, 3] {
        let repair = RepairPolicy { max_repairs: repairs };
        assert!(policy().validate_for(&nodes(), Some(&repair)).is_err());
    }
}

#[test]
fn requires_nonblank_exact_existing_node_id() {
    for id in ["", " \t", "missing", " validate", "Validate"] {
        let mut value = policy();
        value.node_id = id.into();
        assert!(admitted(&value, &nodes()).is_err(), "id={id:?}");
    }
}

#[test]
fn rejects_empty_and_excess_initial_nodes() {
    assert!(admitted(&policy(), &[]).is_err());
    let mut graph = nodes();
    graph.push(node("extra", &[], &["extra.rs"]));
    assert!(admitted(&policy(), &graph).is_err());
}

#[test]
fn rejects_nonterminal_and_disconnected_final_nodes() {
    let mut value = policy();
    value.node_id = "browser".into();
    assert!(admitted(&value, &nodes()).is_err());
    let mut graph = nodes();
    graph[1].depends_on.clear();
    assert!(admitted(&policy(), &graph).is_err());
}

#[test]
fn rejects_duplicate_ids_and_missing_dependencies() {
    let mut graph = nodes();
    graph[0].id = "browser".into();
    assert!(admitted(&policy(), &graph).is_err());
    let mut graph = nodes();
    graph[0].depends_on.push("missing".into());
    assert!(admitted(&policy(), &graph).is_err());
}

#[test]
fn rejects_missing_or_nonliteral_ownership_coverage() {
    for owns in [
        vec![],
        vec!["src/backend.rs", "web/"],
        vec!["SRC/", "web/", "README.md"],
        vec!["src/backend.rs", "web", "README.md"],
        vec!["src/backend.rs", "web/page.html", "README.md"],
    ] {
        let mut graph = nodes();
        graph[2].owns = owns.into_iter().map(String::from).collect();
        assert!(admitted(&policy(), &graph).is_err());
    }
    let mut graph = nodes();
    graph[0].owns = vec!["src-extra/app.rs".into()];
    graph[2].owns = vec!["src/".into(), "web/".into(), "README.md".into()];
    assert!(admitted(&policy(), &graph).is_err());
}

#[test]
fn wire_round_trips_exact_fields_without_semantic_admission() {
    let parsed = policy();
    assert_eq!(serde_json::to_string(&parsed).unwrap(), WIRE);
    let raw = WIRE.replace("validate", " Validate ").replace(":240", ":0");
    let parsed: FinalCorrectionPolicy = serde_json::from_str(&raw).unwrap();
    assert_eq!(parsed.node_id, " Validate ");
    assert!(admitted(&parsed, &nodes()).is_err());
}

#[test]
fn wire_requires_literal_root_and_limits_objects() {
    for raw in ["[]", "null", "true", "1", "1.0", r#""object""#] {
        assert!(serde_json::from_str::<FinalCorrectionPolicy>(raw).is_err(), "{raw}");
    }
    let positional = format!(r#"["validate",{LIMITS}]"#);
    assert!(serde_json::from_str::<FinalCorrectionPolicy>(&positional).is_err());
    for limits in ["[]", "[1,4,240]", "null", "true", "1", "1.0", r#""object""#] {
        let raw = format!(r#"{{"node_id":"validate","limits":{limits}}}"#);
        assert!(serde_json::from_str::<FinalCorrectionPolicy>(&raw).is_err(), "{raw}");
    }
}

#[test]
fn wire_rejects_duplicate_unknown_and_missing_fields() {
    for field in [r#""node_id":"validate""#, &format!(r#""limits":{LIMITS}"#)] {
        let duplicate = format!("{{{field},{}", &WIRE[1..]);
        let missing = WIRE.replace(&format!("{field},"), "").replace(&format!(",{field}"), "");
        assert!(serde_json::from_str::<FinalCorrectionPolicy>(&duplicate).is_err());
        assert!(serde_json::from_str::<FinalCorrectionPolicy>(&missing).is_err());
    }
    for field in ["max_repairs", "max_worker_calls", "final_timeout_secs"] {
        let number = match field { "max_repairs" => 1, "max_worker_calls" => 4, _ => 240 };
        let entry = format!("\"{field}\":{number}");
        let duplicate = WIRE.replace(&entry, &format!("{entry},{entry}"));
        let missing = WIRE.replace(&format!("{entry},"), "").replace(&format!(",{entry}"), "");
        assert!(serde_json::from_str::<FinalCorrectionPolicy>(&duplicate).is_err());
        assert!(serde_json::from_str::<FinalCorrectionPolicy>(&missing).is_err());
    }
    for raw in [WIRE.replacen('{', "{\"extra\":0,", 1), WIRE.replace("\"max_repairs\"", "\"extra\":0,\"max_repairs\"")] {
        assert!(serde_json::from_str::<FinalCorrectionPolicy>(&raw).is_err());
    }
}

#[test]
fn wire_rejects_wrong_leaf_types_and_trailing_data() {
    for bad in ["true", "false", "null", "1.0", "-1", "\"1\"", "[]", "{}"] {
        for entry in ["\"max_repairs\":1", "\"max_worker_calls\":4", "\"final_timeout_secs\":240"] {
            let key = entry.split(':').next().unwrap();
            let raw = WIRE.replace(entry, &format!("{key}:{bad}"));
            assert!(serde_json::from_str::<FinalCorrectionPolicy>(&raw).is_err(), "{raw}");
        }
    }
    for bad in ["true", "false", "null", "1", "1.0", "-1", "[]", "{}"] {
        let raw = WIRE.replace("\"validate\"", bad);
        assert!(serde_json::from_str::<FinalCorrectionPolicy>(&raw).is_err(), "{raw}");
    }
    assert!(serde_json::from_str::<FinalCorrectionPolicy>(&format!("{WIRE} {{}} ")).is_err());
}
