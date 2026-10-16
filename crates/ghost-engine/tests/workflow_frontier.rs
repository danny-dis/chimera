use ghost_core::ids::JobId;
use ghost_engine::workflow::{frontier, Node, NodeState};
use std::collections::BTreeMap;

fn node(id: &str, depends_on: &[&str]) -> Node {
    Node {
        id: id.into(),
        depends_on: depends_on.iter().map(|s| (*s).into()).collect(),
        spec: "unused".into(),
        test_command: "unused".into(),
        owns: vec![id.into()],
    }
}

#[test]
fn diamond_join_waits_for_every_durable_accepted_parent() {
    let nodes = [
        node("root", &[]),
        node("left", &["root"]),
        node("right", &["root"]),
        node("join", &["left", "right"]),
    ];
    let mut states: BTreeMap<_, _> = nodes
        .iter()
        .map(|n| (n.id.clone(), NodeState::Pending))
        .collect();
    assert_eq!(frontier(&nodes, &states), vec![0]);
    let accepted = || NodeState::Accepted {
        attempt: JobId::new(),
        commit: "unused".into(),
        repo: "unused".into(),
        run_log: "unused".into(),
    };
    states.insert("root".into(), accepted());
    assert_eq!(frontier(&nodes, &states), vec![1, 2]);
    states.insert("left".into(), accepted());
    for blocker in [
        NodeState::Pending,
        NodeState::Running {
            attempt: JobId::new(),
        },
        NodeState::Failed {
            attempt: JobId::new(),
            reason: "failed".into(),
        },
        NodeState::Unknown {
            attempt: JobId::new(),
            reason: "cancelled or interrupted".into(),
        },
    ] {
        states.insert("right".into(), blocker);
        assert!(!frontier(&nodes, &states).contains(&3));
    }
    states.remove("right");
    assert!(!frontier(&nodes, &states).contains(&3));
    states.insert("right".into(), accepted());
    assert_eq!(frontier(&nodes, &states), vec![3]);
}
