use super::{bounded, marker};
use crate::workflow_support::{Fixture, Writer};
use ghost_engine::workflow::{execute_with_limit, step_with_limit, NodeState};

#[tokio::test]
async fn overlapping_ownership_is_rejected_before_dispatch() {
    for (left, right) in [
        ("same.txt", "same.txt"),
        ("Case.txt", "case.txt"),
        ("src/", "src/item.txt"),
        ("src/item.txt", "src/"),
        ("src", "src/item.txt"),
    ] {
        let f = Fixture::new();
        f.edit(|v| {
            v["nodes"].as_array_mut().unwrap().truncate(2);
            v["nodes"][1]["depends_on"] = serde_json::json!([]);
            v["nodes"][0]["owns"] = serde_json::json!([left]);
            v["nodes"][1]["owns"] = serde_json::json!([right]);
            v["final_command"] = "true".into();
        });
        let worker = Writer::new();
        let error = bounded(execute_with_limit(&f.plan(), &f.options, worker.clone(), 2))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("ownership conflict"), "{error}");
        assert_eq!(worker.count(), 0);
        assert!(f
            .state()
            .nodes
            .values()
            .all(|s| matches!(s, NodeState::Pending)));
        assert!(!marker(&f).exists());
    }
}

#[tokio::test]
async fn independently_passing_branches_cannot_regress_an_accepted_combined_check() {
    let f = Fixture::new();
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(2);
        v["nodes"][1]["depends_on"] = serde_json::json!([]);
        v["nodes"][0]["test_command"] = "test -f first.txt && test ! -f left.txt".into();
        v["final_command"] = "true".into();
    });
    // The generic Writer's second slice requires first.txt. Supply an independent writer.
    let worker = super::Probe::serial();
    let error = bounded(execute_with_limit(&f.plan(), &f.options, worker.clone(), 2))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("did not qualify"), "{error}");
    assert_eq!(worker.count(), 2);
    let state = f.state();
    assert!(matches!(state.nodes["first"], NodeState::Accepted { .. }));
    assert!(matches!(state.nodes["left"], NodeState::Failed { .. }));
    assert!(!state.accepted);
    assert!(state.current_repo.join("first.txt").is_file());
    assert!(!state.current_repo.join("left.txt").exists());
    assert!(matches!(state.final_state, NodeState::Pending));
    let next = Writer::new();
    assert!(
        bounded(execute_with_limit(&f.plan(), &f.options, next.clone(), 2))
            .await
            .is_err()
    );
    assert_eq!(next.count(), 0);
    assert!(!marker(&f).exists());
}

fn single() -> Fixture {
    let f = Fixture::new();
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(1);
        v["final_command"] = "test -f first.txt".into();
    });
    f
}

#[tokio::test]
async fn missing_integrated_criterion_output_blocks_resume_without_replay() {
    let f = single();
    let plan = f.plan();
    let state = bounded(step_with_limit(&plan, &f.options, Writer::new(), 2))
        .await
        .unwrap();
    let NodeState::Accepted { run_log, .. } = &state.nodes["first"] else {
        panic!("not accepted")
    };
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(run_log.with_extension("acceptance.json")).unwrap())
            .unwrap();
    let path = report["evidence"]["results"][0]["evidence_refs"][0]
        .as_str()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    let worker = Writer::new();
    assert!(
        bounded(execute_with_limit(&plan, &f.options, worker.clone(), 2))
            .await
            .is_err()
    );
    assert_eq!(worker.count(), 0);
}

#[tokio::test]
async fn missing_integrated_regression_output_blocks_accepted_resume() {
    let f = single();
    let plan = f.plan();
    let state = bounded(execute_with_limit(&plan, &f.options, Writer::new(), 2))
        .await
        .unwrap();
    assert!(state.accepted);
    let NodeState::Accepted { run_log, .. } = &state.nodes["first"] else {
        panic!("not accepted")
    };
    std::fs::remove_file(run_log.with_extension("regression.txt")).unwrap();
    let worker = Writer::new();
    assert!(
        bounded(execute_with_limit(&plan, &f.options, worker.clone(), 2))
            .await
            .is_err()
    );
    assert_eq!(worker.count(), 0);
}
