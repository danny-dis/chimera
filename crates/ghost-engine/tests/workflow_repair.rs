mod repair_support;
mod workflow_support;

use repair_support::RepairWorker;

use ghost_engine::workflow::{execute, execute_with_limit, NodeState, Plan, RunOptions};
use std::sync::Arc;
use workflow_support::{Fixture, Writer};

#[tokio::test]
async fn explicit_zero_budget_stops_after_initial_test_failure() {
    let f = Fixture::new();
    assert!(f.dir.path().is_dir());
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(1);
        v["nodes"][0]["test_command"] = "printf 'repair budget failure'; exit 7".into();
        v["repair"] = serde_json::json!({"max_repairs": 0});
        v["final_command"] = "test -f first.txt".into();
    });
    let plan = f.plan();
    let worker = Writer::new();
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(
        worker.count(),
        1,
        "zero repair budget dispatched another worker"
    );
    assert!(matches!(f.state().nodes["first"], NodeState::Failed { .. }));
    assert!(!f.state().accepted);
    let calls = worker.count();
    assert!(execute(&plan, &f.options, Arc::clone(&worker) as _)
        .await
        .is_err());
    assert_eq!(worker.count(), calls, "failed workflow replayed work");
}

fn repair_fixture(max_repairs: u32) -> Fixture {
    let f = Fixture::new();
    assert!(f.dir.path().is_dir());
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(1);
        v["nodes"][0]["test_command"] = "test \"$(cat first.txt)\" = right".into();
        v["repair"] = serde_json::json!({"max_repairs": max_repairs});
        v["final_command"] = "test \"$(cat first.txt)\" = right".into();
    });
    f
}

#[tokio::test]
async fn first_scope_escape_stops_before_a_retry_can_hide_it() {
    let f = repair_fixture(2);
    let worker = RepairWorker::new(2, Some(1));
    let result = execute(&f.plan(), &f.options, worker.clone()).await;
    assert!(result.is_err(), "later worker hid the first scope escape");
    assert_eq!(worker.count(), 1, "scope escape allowed another worker");
    assert!(matches!(f.state().nodes["first"], NodeState::Failed { .. }));
    assert_eq!(f.state().current_repo, f.state().origin_repo);
}

#[tokio::test]
async fn failed_attempt_bytes_survive_successful_repair() {
    let f = repair_fixture(1);
    let worker = RepairWorker::new(2, None);
    let state = execute(&f.plan(), &f.options, worker.clone())
        .await
        .unwrap();
    assert!(state.accepted);
    assert_eq!(worker.count(), 2);
    let requests = worker.requests.lock().unwrap();
    assert_eq!(requests[0].workspace, requests[1].workspace);
    assert_ne!(requests[0].task_id, requests[1].task_id);
    assert!(requests[1].prompt.contains("Previous attempt failed tests"));
    assert!(requests
        .iter()
        .all(|r| r.prompt.contains("Approved file ownership") && r.budgets.max_retries == 1));
    let NodeState::Accepted { run_log, .. } = &state.nodes["first"] else {
        panic!("not accepted")
    };
    for (attempt, expected) in [(1, "wrong"), (2, "right")] {
        let patch = run_log.with_extension(format!("attempt-{attempt}.worker.patch"));
        assert!(std::fs::read_to_string(&patch).unwrap().contains(expected));
        let tree = std::fs::read_to_string(
            run_log.with_extension(format!("attempt-{attempt}.worker.tree")),
        )
        .unwrap();
        let repo = f.dir.path().join(format!("reconstruct-{attempt}"));
        workflow_support::git(
            f.dir.path(),
            &[
                "clone",
                "--no-hardlinks",
                f.options.repo.to_str().unwrap(),
                repo.to_str().unwrap(),
            ],
        );
        let patch_text = patch.to_string_lossy();
        let patch_arg = patch_text.strip_prefix(r"\\?\").unwrap_or(&patch_text);
        workflow_support::git(&repo, &["apply", "--index", patch_arg]);
        assert_eq!(workflow_support::git(&repo, &["write-tree"]), tree.trim());
        assert!(run_log
            .with_extension(format!("attempt-{attempt}.regression.txt"))
            .is_file());
    }
}

#[tokio::test]
async fn nonzero_worker_exit_is_not_a_test_repair() {
    let f = repair_fixture(2);
    let mut worker = RepairWorker::new(2, None);
    Arc::get_mut(&mut worker).unwrap().exit_code = 7;
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(
        worker.count(),
        1,
        "unhealthy worker was retried as a test repair"
    );
    assert!(matches!(f.state().nodes["first"], NodeState::Failed { .. }));
}

#[tokio::test]
async fn verifier_mutation_stops_without_repairing_its_side_effects() {
    let f = repair_fixture(2);
    f.edit(|v| {
        v["nodes"][0]["test_command"] = "printf changed > first.txt; exit 9".into();
    });
    let worker = RepairWorker::new(1, None);
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(
        worker.count(),
        1,
        "verifier mutation triggered worker replay"
    );
}

async fn missing_failed_patch_blocks_resume(limit: usize) {
    let f = repair_fixture(1);
    let worker = RepairWorker::new(2, None);
    let plan = f.plan();
    let state = execute_with_limit(&plan, &f.options, worker.clone(), limit)
        .await
        .unwrap();
    let NodeState::Accepted { run_log, .. } = &state.nodes["first"] else {
        panic!("not accepted")
    };
    let source = if limit == 2 {
        let proof: serde_json::Value =
            serde_json::from_slice(&std::fs::read(run_log).unwrap()).unwrap();
        std::path::PathBuf::from(proof["qualified_source"]["run_log"].as_str().unwrap())
    } else {
        run_log.clone()
    };
    std::fs::remove_file(source.with_extension("attempt-1.worker.patch")).unwrap();
    assert!(
        execute_with_limit(&plan, &f.options, worker.clone(), limit)
            .await
            .is_err(),
        "accepted resume ignored missing failed-attempt patch"
    );
    assert_eq!(worker.count(), 2, "missing evidence replayed workers");
}

#[tokio::test]
async fn missing_failed_patch_blocks_serial_resume() {
    missing_failed_patch_blocks_resume(1).await;
}

#[tokio::test]
async fn missing_failed_patch_blocks_parallel_resume() {
    missing_failed_patch_blocks_resume(2).await;
}

#[tokio::test]
async fn exact_two_repair_budget_exhausts_without_acceptance_or_replay() {
    let f = repair_fixture(2);
    let plan = f.plan();
    let worker = RepairWorker::new(99, None);
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(worker.count(), 3);
    assert!(matches!(f.state().nodes["first"], NodeState::Failed { .. }));
    assert!(!f.state().accepted);
    assert_eq!(f.state().current_repo, f.state().origin_repo);
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(worker.count(), 3);
}

#[tokio::test]
async fn repaired_attempt_cannot_escape_ownership() {
    let f = repair_fixture(2);
    let worker = RepairWorker::new(2, Some(2));
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 2);
    assert!(matches!(f.state().nodes["first"], NodeState::Failed { .. }));
}

#[tokio::test]
async fn uncertain_worker_effects_are_not_repaired_or_bypassed() {
    let f = repair_fixture(2);
    let mut worker = RepairWorker::new(1, None);
    Arc::get_mut(&mut worker).unwrap().transport_error = true;
    let plan = f.plan();
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(worker.count(), 1);
    assert!(matches!(
        f.state().nodes["first"],
        NodeState::Unknown { .. }
    ));
    let alternate = RunOptions {
        repo: f.options.repo.clone(),
        state_dir: f.dir.path().join("alternate"),
        runtime: f.options.runtime.clone(),
    };
    assert!(execute(&plan, &alternate, worker.clone()).await.is_err());
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn changed_repair_policy_cannot_resume_an_accepted_workflow() {
    let f = repair_fixture(1);
    let worker = RepairWorker::new(1, None);
    assert!(
        execute(&f.plan(), &f.options, worker.clone())
            .await
            .unwrap()
            .accepted
    );
    f.edit(|v| {
        v["repair"]["max_repairs"] = 2.into();
    });
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 1);
    f.edit(|v| {
        v.as_object_mut().unwrap().remove("repair");
    });
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 1);
}

#[test]
fn invalid_repair_budgets_are_rejected_before_execution() {
    let f = repair_fixture(0);
    for invalid in [
        serde_json::json!(-1),
        serde_json::json!(3),
        serde_json::json!("2"),
        serde_json::json!(1.5),
    ] {
        f.edit(|v| {
            v["repair"]["max_repairs"] = invalid;
        });
        assert!(Plan::load(&f.path).is_err());
        assert!(!f.options.state_dir.exists());
    }
}
