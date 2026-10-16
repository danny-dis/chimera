use super::{bounded, marker, Probe};
use crate::workflow_support::{Fixture, Writer};
use ghost_core::worker::RuntimeId;
use ghost_engine::workflow::{execute_with_limit, NodeState, RunOptions};
use std::sync::Arc;

#[tokio::test]
async fn known_failure_drains_successful_sibling_and_blocks_downstream_without_replay() {
    let f = Fixture::new();
    let plan = f.plan();
    let mut worker = Probe::gated();
    Arc::get_mut(&mut worker).unwrap().unowned_left = true;
    let barrier = worker.barrier.as_ref().unwrap().clone();
    let mut run = Box::pin(execute_with_limit(&plan, &f.options, worker.clone(), 2));
    tokio::select! {
        result = &mut run => panic!("expected two running workers: {result:?}"),
        _ = bounded(barrier.wait()) => {},
    }
    worker.left_gate.as_ref().unwrap().add_permits(1);
    tokio::select! {
        result = &mut run => panic!("returned before draining right: {result:?}"),
        _ = bounded(worker.wait_completed("left")) => {},
    }
    assert!(!worker.completed("right"));
    worker.right_gate.as_ref().unwrap().add_permits(1);
    assert!(bounded(run).await.is_err());
    assert!(
        worker.completed("right"),
        "known failure abandoned a running sibling"
    );
    assert_eq!(worker.count(), 3);
    let state = f.state();
    assert!(!state.accepted);
    assert!(matches!(state.nodes["left"], NodeState::Failed { .. }));
    assert!(matches!(
        state.nodes["right"],
        NodeState::Accepted { .. } | NodeState::Failed { .. }
    ));
    assert!(matches!(state.nodes["join"], NodeState::Pending));
    assert!(matches!(state.final_state, NodeState::Pending));
    assert!(
        !marker(&f).exists(),
        "fully known wave retained unresolved effects"
    );
    let next = Writer::new();
    assert!(
        bounded(execute_with_limit(&plan, &f.options, next.clone(), 2))
            .await
            .is_err()
    );
    assert_eq!(next.count(), 0);
}

#[tokio::test]
async fn uncertain_sibling_withholds_integration_even_when_other_builder_succeeds() {
    let f = Fixture::new();
    let plan = f.plan();
    let mut worker = Probe::gated();
    Arc::get_mut(&mut worker).unwrap().unknown_left = true;
    let barrier = worker.barrier.as_ref().unwrap().clone();
    let mut run = Box::pin(execute_with_limit(&plan, &f.options, worker.clone(), 2));
    tokio::select! {
        result = &mut run => panic!("expected two running workers: {result:?}"),
        _ = bounded(barrier.wait()) => {},
    }
    let before = f.state();
    worker.release();
    assert!(bounded(run).await.is_err());
    assert!(worker.completed("right"));
    assert_eq!(worker.count(), 3);
    let state = f.state();
    assert!(matches!(state.nodes["left"], NodeState::Unknown { .. }));
    assert_eq!(state.current_repo, before.current_repo);
    assert_eq!(state.current_commit, before.current_commit);
    assert!(matches!(state.nodes["join"], NodeState::Pending));
    assert!(matches!(state.final_state, NodeState::Pending));
    assert!(marker(&f).is_file());
    let next = Writer::new();
    assert!(
        bounded(execute_with_limit(&plan, &f.options, next.clone(), 2))
            .await
            .is_err()
    );
    assert_eq!(next.count(), 0);
}

#[tokio::test]
async fn dropping_two_running_attempts_marks_both_unknown_and_fences_every_state_root() {
    let f = Fixture::new();
    let plan = f.plan();
    let worker = Probe::gated();
    let barrier = worker.barrier.as_ref().unwrap().clone();
    let interrupted;
    {
        let mut run = Box::pin(execute_with_limit(&plan, &f.options, worker.clone(), 2));
        tokio::select! {
            result = &mut run => panic!("expected two running workers: {result:?}"),
            _ = bounded(barrier.wait()) => {},
        }
        interrupted = f.state();
        let pending = std::fs::read_to_string(marker(&f)).unwrap();
        let mut attempts = Vec::new();
        for id in ["left", "right"] {
            let NodeState::Running { attempt } = interrupted.nodes[id] else {
                panic!("{id} effects were not preceded by durable Running state");
            };
            assert!(
                pending.contains(&attempt.to_string()),
                "marker omitted {id}"
            );
            attempts.push(attempt);
        }
        assert_ne!(attempts[0], attempts[1]);
        assert!(!worker.completed("left") && !worker.completed("right"));
    }
    let next = Writer::new();
    assert!(
        bounded(execute_with_limit(&plan, &f.options, next.clone(), 2))
            .await
            .is_err()
    );
    let recovered = f.state();
    for id in ["left", "right"] {
        let NodeState::Running { attempt: original } = interrupted.nodes[id] else {
            unreachable!()
        };
        assert!(
            matches!(recovered.nodes[id], NodeState::Unknown { attempt, .. } if attempt == original)
        );
    }
    assert_eq!(recovered.current_commit, interrupted.current_commit);
    assert!(matches!(recovered.nodes["join"], NodeState::Pending));
    assert_eq!(worker.count(), 3);
    assert_eq!(next.count(), 0);
    let other = RunOptions {
        repo: f.options.repo.clone(),
        state_dir: f.dir.path().join("alternate-state"),
        runtime: RuntimeId::Custom("fixture".into()),
    };
    assert!(bounded(execute_with_limit(&plan, &other, next.clone(), 2))
        .await
        .is_err());
    assert_eq!(next.count(), 0);
    assert!(marker(&f).is_file());

    // A restored checkpoint concluding only one exact attempt must not release
    // the marker's sibling. Reuse real retained evidence to reach the fence.
    let mut stale = interrupted.clone();
    let NodeState::Running {
        attempt: left_attempt,
    } = interrupted.nodes["left"]
    else {
        unreachable!()
    };
    let mut concluded = interrupted.nodes["first"].clone();
    let NodeState::Accepted { attempt, .. } = &mut concluded else {
        unreachable!()
    };
    *attempt = left_attempt;
    stale.nodes.insert("left".into(), concluded);
    stale.nodes.insert("right".into(), NodeState::Pending);
    let pending = std::fs::read(marker(&f)).unwrap();
    std::fs::write(
        f.options.state_dir.join("state.json"),
        serde_json::to_vec(&stale).unwrap(),
    )
    .unwrap();
    assert!(
        bounded(execute_with_limit(&plan, &f.options, next.clone(), 2))
            .await
            .is_err()
    );
    assert_eq!(
        std::fs::read(marker(&f)).unwrap(),
        pending,
        "one concluded attempt cleared sibling authority"
    );
    assert!(bounded(execute_with_limit(&plan, &other, next.clone(), 2))
        .await
        .is_err());
    assert_eq!(next.count(), 0);
}
