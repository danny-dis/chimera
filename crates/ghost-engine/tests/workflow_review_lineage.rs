mod workflow_support;

use async_trait::async_trait;
use ghost_core::{
    error::Result,
    worker::{WorkerRequest, WorkerResult},
};
use ghost_engine::{
    slice::runner::SliceWorker,
    workflow::{execute, review, NodeState, RunOptions, WorkflowState},
};
use std::sync::Arc;
use workflow_support::{git, Fixture, Writer};

fn two_nodes() -> Fixture {
    let f = Fixture::new();
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(2);
        v["final_command"] = "test -f left.txt".into();
    });
    f
}

fn save(f: &Fixture, state: &WorkflowState) {
    std::fs::write(
        f.options.state_dir.join("state.json"),
        serde_json::to_vec(state).unwrap(),
    )
    .unwrap();
}

#[tokio::test]
async fn serial_review_rejects_an_unaccepted_tip_with_intact_node_evidence() {
    let f = two_nodes();
    let plan = f.plan();
    let mut state = execute(&plan, &f.options, Writer::new()).await.unwrap();
    review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .unwrap();
    let alternative = f.dir.path().join("alternative");
    git(
        &f.options.repo,
        &[
            "worktree",
            "add",
            "--detach",
            alternative.to_str().unwrap(),
            &state.base_commit,
        ],
    );
    std::fs::write(alternative.join("unreviewed.txt"), "not accepted").unwrap();
    git(&alternative, &["add", "unreviewed.txt"]);
    git(&alternative, &["commit", "-m", "unreviewed fork"]);
    state.current_repo = alternative.canonicalize().unwrap();
    state.current_commit = git(&alternative, &["rev-parse", "HEAD"]);
    let NodeState::Accepted { repo, commit, .. } = &mut state.final_state else {
        panic!("final state not accepted")
    };
    *repo = state.current_repo.clone();
    *commit = state.current_commit.clone();
    save(&f, &state);
    assert!(
        review(&plan, &f.options.repo, &f.options.state_dir)
            .await
            .is_err(),
        "review exported a tip not established by its accepted task evidence"
    );
}

#[tokio::test]
async fn serial_review_rejects_a_base_that_omits_the_first_accepted_task() {
    let f = two_nodes();
    let plan = f.plan();
    let mut state = execute(&plan, &f.options, Writer::new()).await.unwrap();
    let NodeState::Accepted { commit, .. } = &state.nodes["first"] else {
        panic!("first task not accepted")
    };
    state.base_commit = commit.clone();
    git(
        &f.options.repo,
        &["checkout", "--detach", &state.base_commit],
    );
    save(&f, &state);
    assert!(
        review(&plan, &f.options.repo, &f.options.state_dir)
            .await
            .is_err(),
        "review accepted a base disconnected from the first task's actual parent"
    );
}

#[tokio::test]
async fn serial_review_rejects_a_foreign_repository_with_identical_task_objects() {
    let f = two_nodes();
    let plan = f.plan();
    let mut state = execute(&plan, &f.options, Writer::new()).await.unwrap();
    let foreign = f.dir.path().join("foreign");
    git(
        f.dir.path(),
        &[
            "clone",
            "--no-hardlinks",
            "--no-checkout",
            f.options.repo.to_str().unwrap(),
            foreign.to_str().unwrap(),
        ],
    );
    let NodeState::Accepted { commit, repo, .. } = state.nodes.get_mut("first").unwrap() else {
        panic!("first task not accepted")
    };
    git(&foreign, &["checkout", "--detach", commit]);
    assert_eq!(git(&foreign, &["rev-parse", "HEAD"]), *commit);
    *repo = foreign.canonicalize().unwrap();
    save(&f, &state);
    assert!(
        review(&plan, &f.options.repo, &f.options.state_dir)
            .await
            .is_err(),
        "review accepted task evidence from a different Git common directory"
    );
}

struct AlternativeWriter(Arc<Writer>);

#[async_trait]
impl SliceWorker for AlternativeWriter {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        let first = req.prompt.contains("Goal: Write first");
        let workspace = req.workspace.clone();
        let result = self.0.execute(req).await?;
        if first {
            std::fs::write(workspace.join("first.txt"), "another valid first task")?;
        }
        Ok(result)
    }
}

#[tokio::test]
async fn serial_review_rejects_spliced_valid_attempts_that_break_the_parent_chain() {
    let f = two_nodes();
    let plan = f.plan();
    let mut state = execute(&plan, &f.options, Writer::new()).await.unwrap();
    let other = RunOptions {
        repo: f.options.repo.clone(),
        state_dir: f.dir.path().join("other-state"),
        runtime: f.options.runtime.clone(),
    };
    let other_state = execute(&plan, &other, Arc::new(AlternativeWriter(Writer::new())))
        .await
        .unwrap();
    assert!(other_state.accepted);
    review(&plan, &other.repo, &other.state_dir).await.unwrap();
    assert_ne!(state.nodes["first"], other_state.nodes["first"]);
    state
        .nodes
        .insert("first".into(), other_state.nodes["first"].clone());
    save(&f, &state);
    assert!(
        review(&plan, &f.options.repo, &f.options.state_dir)
            .await
            .is_err(),
        "review accepted individually valid tasks from incompatible parent chains"
    );
}

#[tokio::test]
async fn serial_review_accepts_dependency_order_instead_of_declaration_order() {
    let f = two_nodes();
    f.edit(|v| v["nodes"].as_array_mut().unwrap().swap(0, 1));
    let plan = f.plan();
    let worker = Writer::new();
    let state = execute(&plan, &f.options, worker.clone()).await.unwrap();
    assert!(state.accepted);
    assert!(f.state().accepted);
    let packet = review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .unwrap();
    assert_eq!(packet.candidate_commit, state.current_commit);
    assert_eq!(worker.count(), 2);
}
