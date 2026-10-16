mod parallel_support;
mod workflow_support;

use ghost_engine::workflow::{execute, execute_with_limit, step_with_limit, NodeState};
use parallel_support::{add_third_branch, assert_integrated, bounded, Probe};
use workflow_support::{git, Fixture, Writer};

#[tokio::test]
async fn barrier_proves_overlap_isolated_shared_head_and_joined_outputs() {
    let f = Fixture::new();
    let original = git(&f.options.repo, &["rev-parse", "HEAD"]);
    let plan = f.plan();
    let worker = Probe::gated();
    let barrier = worker.barrier.as_ref().unwrap().clone();
    let mut run = Box::pin(execute_with_limit(&plan, &f.options, worker.clone(), 2));
    tokio::select! {
        result = &mut run => panic!("workers never overlapped: {result:?}"),
        _ = bounded(barrier.wait()) => {},
    }
    let during = f.state();
    for id in ["left", "right"] {
        assert!(matches!(during.nodes[id], NodeState::Running { .. }));
    }
    assert!(matches!(during.nodes["join"], NodeState::Pending));
    assert_eq!(worker.peak(), 2);
    let seen = worker.observations();
    let left = seen.iter().find(|s| s.id == "left").unwrap();
    let right = seen.iter().find(|s| s.id == "right").unwrap();
    assert_ne!(left.workspace, right.workspace);
    assert_ne!(left.workspace, f.options.repo);
    assert_ne!(right.workspace, f.options.repo);
    assert_eq!(left.head, during.current_commit);
    assert_eq!(right.head, during.current_commit);
    assert_eq!(left.files, ["first"]);
    assert_eq!(right.files, ["first"]);
    // Complete right first; publication must still respect declaration order.
    worker.right_gate.as_ref().unwrap().add_permits(1);
    tokio::select! {
        result = &mut run => panic!("left was not drained: {result:?}"),
        _ = bounded(worker.wait_completed("right")) => {},
    }
    assert!(!worker.completed("left"));
    assert_eq!(f.state().current_commit, during.current_commit);
    worker.left_gate.as_ref().unwrap().add_permits(1);
    let state = bounded(run).await.unwrap();
    assert!(state.accepted);
    assert_eq!(worker.count(), 4);
    assert_integrated(&state, &["first", "left", "right", "join"]);
    let joined = worker
        .observations()
        .into_iter()
        .find(|s| s.id == "join")
        .unwrap();
    assert!(joined.files.contains(&"left".into()));
    assert!(joined.files.contains(&"right".into()));
    assert_eq!(git(&f.options.repo, &["rev-parse", "HEAD"]), original);
    let commits = git(
        &state.current_repo,
        &[
            "rev-list",
            "--reverse",
            "--first-parent",
            &format!("{}..{}", during.current_commit, state.current_commit),
        ],
    );
    let trees: Vec<_> = commits
        .lines()
        .map(|commit| git(&state.current_repo, &["ls-tree", "--name-only", commit]))
        .collect();
    let introduced = |file: &str| {
        trees
            .iter()
            .position(|tree| tree.lines().any(|p| p == file))
            .unwrap()
    };
    assert!(
        introduced("left.txt") < introduced("right.txt"),
        "completion order changed integration order"
    );
}

#[tokio::test]
async fn one_ready_wave_is_durable_and_resume_replays_no_accepted_work() {
    let f = Fixture::new();
    let worker = Probe::serial();
    let plan = f.plan();
    let first = bounded(step_with_limit(&plan, &f.options, worker.clone(), 2))
        .await
        .unwrap();
    assert!(!first.accepted);
    assert_eq!(worker.count(), 1);
    let wave = bounded(step_with_limit(&plan, &f.options, worker.clone(), 2))
        .await
        .unwrap();
    assert!(!wave.accepted);
    assert_eq!(worker.count(), 3);
    assert_integrated(&wave, &["first", "left", "right"]);
    assert!(matches!(wave.nodes["join"], NodeState::Pending));
    assert_eq!(f.state().current_commit, wave.current_commit);
    let resumed = Probe::serial();
    assert!(
        bounded(execute_with_limit(&plan, &f.options, resumed.clone(), 2))
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(resumed.count(), 1);
    assert_eq!(resumed.observations()[0].id, "join");
    let no_replay = Writer::new();
    assert!(
        bounded(execute_with_limit(&plan, &f.options, no_replay.clone(), 2))
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(no_replay.count(), 0);
}

#[tokio::test]
async fn two_worker_cap_leaves_third_ready_branch_pending_until_next_wave() {
    let f = Fixture::new();
    add_third_branch(&f);
    let plan = f.plan();
    let worker = Probe::gated();
    let barrier = worker.barrier.as_ref().unwrap().clone();
    let mut run = Box::pin(execute_with_limit(&plan, &f.options, worker.clone(), 2));
    tokio::select! {
        result = &mut run => panic!("expected a blocked two-worker wave: {result:?}"),
        _ = bounded(barrier.wait()) => {},
    }
    assert_eq!(worker.count(), 3);
    assert_eq!(worker.peak(), 2);
    assert!(matches!(f.state().nodes["extra"], NodeState::Pending));
    assert!(!worker.observations().iter().any(|s| s.id == "extra"));
    worker.release();
    assert!(bounded(run).await.unwrap().accepted);
    assert_eq!(worker.count(), 5);
    assert_eq!(worker.peak(), 2);
}

#[tokio::test]
async fn default_execute_and_explicit_limit_one_are_serial() {
    for explicit in [false, true] {
        let f = Fixture::new();
        add_third_branch(&f);
        let plan = f.plan();
        let worker = Probe::serial();
        let state = if explicit {
            bounded(execute_with_limit(&plan, &f.options, worker.clone(), 1))
                .await
                .unwrap()
        } else {
            bounded(execute(&plan, &f.options, worker.clone()))
                .await
                .unwrap()
        };
        assert!(state.accepted);
        assert_eq!(worker.count(), 5);
        assert_eq!(worker.peak(), 1);
        let seen = worker.observations();
        let right = seen.iter().find(|s| s.id == "right").unwrap();
        let left = seen.iter().find(|s| s.id == "left").unwrap();
        assert_ne!(left.head, right.head);
        assert!(right.files.contains(&"left".into()));
    }
}

#[tokio::test]
async fn default_step_accepts_one_node_not_the_parallel_ready_wave() {
    let f = Fixture::new();
    let plan = f.plan();
    let worker = Writer::new();
    bounded(ghost_engine::workflow::step(
        &plan,
        &f.options,
        worker.clone(),
    ))
    .await
    .unwrap();
    let state = bounded(ghost_engine::workflow::step(
        &plan,
        &f.options,
        worker.clone(),
    ))
    .await
    .unwrap();
    assert!(matches!(state.nodes["left"], NodeState::Accepted { .. }));
    assert!(matches!(state.nodes["right"], NodeState::Pending));
    assert_eq!(worker.count(), 2);
}

#[tokio::test]
async fn parallel_checkpoint_refuses_weaker_serial_resume_before_dispatch() {
    let f = Fixture::new();
    let plan = f.plan();
    bounded(step_with_limit(&plan, &f.options, Writer::new(), 2))
        .await
        .unwrap();
    let next = Writer::new();
    assert!(bounded(execute(&plan, &f.options, next.clone()))
        .await
        .is_err());
    assert!(bounded(ghost_engine::workflow::step(
        &plan,
        &f.options,
        next.clone()
    ))
    .await
    .is_err());
    assert!(
        bounded(execute_with_limit(&plan, &f.options, next.clone(), 1))
            .await
            .is_err()
    );
    assert_eq!(next.count(), 0);
}

#[tokio::test]
async fn unsupported_limits_are_rejected_before_worker_dispatch_or_state_creation() {
    for limit in [0, 3, usize::MAX] {
        let f = Fixture::new();
        let plan = f.plan();
        let worker = Writer::new();
        assert!(
            bounded(execute_with_limit(&plan, &f.options, worker.clone(), limit))
                .await
                .is_err()
        );
        assert!(
            bounded(step_with_limit(&plan, &f.options, worker.clone(), limit))
                .await
                .is_err()
        );
        assert_eq!(worker.count(), 0);
        assert!(!f.options.state_dir.join("state.json").exists());
    }
}
