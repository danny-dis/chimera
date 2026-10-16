mod workflow_support;

use ghost_engine::workflow::{execute_with_limit, step_with_limit, NodeState};
use std::path::{Path, PathBuf};
use workflow_support::{Fixture, Writer};

fn fixture(nodes: usize) -> Fixture {
    let f = Fixture::new();
    assert!(f.dir.path().is_dir());
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(nodes);
        v["final_command"] = "test -f first.txt".into();
    });
    f
}

fn proof(status: &NodeState) -> PathBuf {
    let NodeState::Accepted { run_log, .. } = status else {
        panic!("not accepted")
    };
    run_log.clone()
}

fn source_proof(integration: &Path) -> PathBuf {
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(integration).unwrap()).unwrap();
    PathBuf::from(value["qualified_source"]["run_log"].as_str().unwrap())
}

#[tokio::test]
async fn missing_original_worker_acceptance_blocks_parallel_resume() {
    let f = fixture(1);
    let plan = f.plan();
    let state = step_with_limit(&plan, &f.options, Writer::new(), 2)
        .await
        .unwrap();
    let source = source_proof(&proof(&state.nodes["first"]));
    assert_eq!(f.state().current_commit, state.current_commit);
    std::fs::remove_file(source.with_extension("acceptance.json")).unwrap();
    let worker = Writer::new();
    assert!(
        execute_with_limit(&plan, &f.options, worker.clone(), 2)
            .await
            .is_err(),
        "resume accepted missing original worker acceptance"
    );
    assert_eq!(worker.count(), 0);
}

#[tokio::test]
async fn missing_original_worker_criterion_output_blocks_parallel_resume() {
    let f = fixture(1);
    let plan = f.plan();
    let state = step_with_limit(&plan, &f.options, Writer::new(), 2)
        .await
        .unwrap();
    let source = source_proof(&proof(&state.nodes["first"]));
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(source.with_extension("acceptance.json")).unwrap())
            .unwrap();
    let output = value["evidence"]["results"][0]["evidence_refs"][0]
        .as_str()
        .unwrap();
    std::fs::remove_file(output).unwrap();
    let worker = Writer::new();
    assert!(
        execute_with_limit(&plan, &f.options, worker.clone(), 2)
            .await
            .is_err(),
        "resume accepted missing original worker output"
    );
    assert_eq!(worker.count(), 0);
}

#[tokio::test]
async fn missing_previous_integration_acceptance_blocks_parallel_resume() {
    let f = fixture(2);
    let plan = f.plan();
    let worker = Writer::new();
    let first = step_with_limit(&plan, &f.options, worker.clone(), 2)
        .await
        .unwrap();
    let old_proof = proof(&first.nodes["first"]);
    let later = step_with_limit(&plan, &f.options, worker.clone(), 2)
        .await
        .unwrap();
    assert_ne!(proof(&later.nodes["first"]), old_proof);
    std::fs::remove_file(old_proof.with_extension("acceptance.json")).unwrap();
    let resumed = Writer::new();
    assert!(
        execute_with_limit(&plan, &f.options, resumed.clone(), 2)
            .await
            .is_err(),
        "resume accepted missing previous integration proof"
    );
    assert_eq!(resumed.count(), 0);
}
