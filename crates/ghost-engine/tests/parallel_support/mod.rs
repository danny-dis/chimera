mod integration;
mod probe;
mod recovery;

use crate::workflow_support::{git, Fixture};
use ghost_engine::workflow::{NodeState, WorkflowState};
pub use probe::Probe;
use std::{future::Future, path::PathBuf, time::Duration};

pub async fn bounded<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(300), future)
        .await
        .expect("parallel workflow exceeded bounded test deadline")
}

pub fn marker(f: &Fixture) -> PathBuf {
    PathBuf::from(git(
        &f.options.repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ))
    .join("ghost-workflow-pending.json")
}

pub fn assert_integrated(state: &WorkflowState, ids: &[&str]) {
    let tree = git(&state.current_repo, &["rev-parse", "HEAD^{tree}"]);
    for id in ids {
        let NodeState::Accepted {
            repo,
            commit,
            run_log,
            ..
        } = &state.nodes[*id]
        else {
            panic!("{id} was not durably accepted: {:?}", state.nodes[*id]);
        };
        assert_eq!(
            repo, &state.current_repo,
            "{id} retained a branch-only repo"
        );
        assert_eq!(
            commit, &state.current_commit,
            "{id} retained a branch-only commit"
        );
        let report: serde_json::Value = serde_json::from_slice(
            &std::fs::read(run_log.with_extension("acceptance.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(report["status"], "passed");
        assert_eq!(report["evidence"]["candidate_tree"], tree);
        assert!(state.current_repo.join(format!("{id}.txt")).is_file());
    }
}

pub fn add_third_branch(f: &Fixture) {
    let spec = f.dir.path().join("extra.md");
    std::fs::write(&spec, "# Spec: Write extra\n## Goal\nCreate extra.txt\n## Acceptance Criteria\n- [ ] extra.txt exists\n").unwrap();
    std::fs::write(
        format!("{}.checks.json", spec.display()),
        serde_json::to_vec(
            &serde_json::json!({"schema_version":1,"policy_id":"workflow-tests-v1","checks":[{
                "criterion_id":"criterion-1","criterion_text":"extra.txt exists",
                "evaluator_id":"file-v1","command":"test -f extra.txt"
            }]}),
        )
        .unwrap(),
    )
    .unwrap();
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().insert(
            3,
            serde_json::json!({
                "id":"extra","depends_on":["first"],"spec":spec,
                "test_command":"test -f extra.txt","owns":["extra.txt"]
            }),
        );
        v["nodes"][4]["depends_on"] = serde_json::json!(["left", "right", "extra"]);
    });
}
