mod workflow_support;
mod publication_support;
#[path = "publication_support/matrix.rs"]
mod matrix;
use ghost_engine::workflow::{execute, NodeState};
use workflow_support::{Fixture, Writer};

fn publication_fixture() -> Fixture {
    publication_support::fixture("refuse")
}

#[tokio::test]
async fn configured_publication_failure_preserves_app_acceptance_and_blocks_replay() {
    let f = publication_fixture();
    let worker = Writer::new();
    let plan = f.plan();
    let first = execute(&plan, &f.options, worker.clone()).await;
    assert!(
        first.is_err(),
        "configured publication was skipped instead of reporting helper refusal"
    );
    let state = f.state();
    assert!(state.accepted, "publication failure must not revoke app acceptance");
    assert!(matches!(state.final_state, NodeState::Accepted { .. }));
    let path = f.options.state_dir.join("publication-state.json");
    let ledger = std::fs::read(&path).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&ledger).unwrap();
    assert_eq!(value["outcome"]["status"], "unknown");
    let marker = workflow_support::git(&f.options.repo, &["rev-parse", "--git-common-dir"]);
    let marker = f.options.repo.join(marker).join("ghost-workflow-pending.json");
    let marker_bytes = std::fs::read(&marker).unwrap();
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(std::fs::read(path).unwrap(), ledger);
    assert_eq!(std::fs::read(marker).unwrap(), marker_bytes);
    assert_eq!(worker.count(), 1);
}
