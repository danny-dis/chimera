mod workflow_support;
use ghost_core::worker::RuntimeId;
use ghost_engine::workflow::{abort, execute, step, NodeState, Plan, RunOptions};
use workflow_support::{Fixture, Writer};

#[tokio::test]
async fn resume_from_durable_checkpoint_does_not_replay_accepted_node() {
    let f = Fixture::new();
    let worker = Writer::new();
    let checkpoint = step(&f.plan(), &f.options, worker.clone()).await.unwrap();
    assert!(!checkpoint.accepted);
    assert!(matches!(
        checkpoint.nodes["first"],
        NodeState::Accepted { .. }
    ));
    assert_eq!(worker.count(), 1);
    let state = execute(&f.plan(), &f.options, worker.clone())
        .await
        .unwrap();
    assert!(state.accepted);
    assert_eq!(worker.count(), 4);
}

#[tokio::test]
async fn dropped_attempt_is_unknown_and_fences_new_workflow_until_explicit_abort() {
    let f = Fixture::new();
    let mut worker = Writer::new();
    std::sync::Arc::get_mut(&mut worker).unwrap().hang = true;
    let plan = f.plan();
    {
        let run = execute(&plan, &f.options, worker.clone());
        tokio::pin!(run);
        tokio::select! {
            result = &mut run => panic!("unexpected completion: {result:?}"),
            _ = worker.started.notified() => {},
        }
        assert!(matches!(
            f.state().nodes["first"],
            NodeState::Running { .. }
        ));
    }
    assert!(execute(&plan, &f.options, Writer::new()).await.is_err());
    assert!(matches!(
        f.state().nodes["first"],
        NodeState::Unknown { .. }
    ));
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn failed_worker_is_not_replayed_and_another_state_root_cannot_bypass_fence() {
    let f = Fixture::new();
    let mut worker = Writer::new();
    std::sync::Arc::get_mut(&mut worker).unwrap().fail = true;
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert!(matches!(
        f.state().nodes["first"],
        NodeState::Unknown { .. }
    ));
    let other = RunOptions {
        repo: f.options.repo.clone(),
        state_dir: f.dir.path().join("other-state"),
        runtime: RuntimeId::Custom("fixture".into()),
    };
    assert!(execute(&f.plan(), &other, worker.clone())
        .await
        .unwrap_err()
        .to_string()
        .contains("unresolved"));
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 1);
    abort(
        &f.options.repo,
        &f.options.state_dir,
        "operator inspected and stopped children; discard candidate",
    )
    .await
    .unwrap();
    assert!(f.state().aborted.is_some());
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn unowned_change_fails_node_and_blocks_all_dependents() {
    let f = Fixture::new();
    let mut worker = Writer::new();
    std::sync::Arc::get_mut(&mut worker).unwrap().extra = true;
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert!(matches!(f.state().nodes["first"], NodeState::Failed { .. }));
    assert!(matches!(f.state().nodes["join"], NodeState::Pending));
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn changed_contract_is_rejected_before_any_more_workers() {
    let f = Fixture::new();
    let worker = Writer::new();
    step(&f.plan(), &f.options, worker.clone()).await.unwrap();
    f.edit(|value| value["final_command"] = "true".into());
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .unwrap_err()
        .to_string()
        .contains("contract"));
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn changed_accepted_candidate_is_rejected_before_resume() {
    let f = Fixture::new();
    let worker = Writer::new();
    let checkpoint = step(&f.plan(), &f.options, worker.clone()).await.unwrap();
    std::fs::write(checkpoint.current_repo.join("first.txt"), "tampered").unwrap();
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .unwrap_err()
        .to_string()
        .contains("changed"));
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn failed_whole_app_check_cannot_become_accepted_on_resume() {
    let f = Fixture::new();
    f.edit(|value| value["final_command"] = "exit 9".into());
    let worker = Writer::new();
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    let state = f.state();
    assert!(!state.accepted);
    assert!(state
        .nodes
        .values()
        .all(|s| matches!(s, NodeState::Accepted { .. })));
    assert!(matches!(state.final_state, NodeState::Failed { .. }));
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 4);
}

#[test]
fn malformed_graphs_and_ownership_are_rejected_at_intake() {
    for mode in ["cycle", "missing", "duplicate", "owner", "blank", "version"] {
        let f = Fixture::new();
        f.edit(|v| match mode {
            "cycle" => v["nodes"][0]["depends_on"] = serde_json::json!(["join"]),
            "missing" => v["nodes"][0]["depends_on"] = serde_json::json!(["missing"]),
            "duplicate" => v["nodes"][1]["id"] = "first".into(),
            "owner" => v["nodes"][0]["owns"] = serde_json::json!(["../escape"]),
            "blank" => v["final_command"] = " ".into(),
            _ => v["schema_version"] = 2.into(),
        });
        assert!(Plan::load(&f.path).is_err(), "accepted malformed {mode}");
        assert!(!f.options.state_dir.exists());
    }
}
