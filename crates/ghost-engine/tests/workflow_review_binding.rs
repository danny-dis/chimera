mod workflow_support;

use ghost_engine::workflow::{execute, execute_with_limit, review};
use workflow_support::{Fixture, Writer};

#[tokio::test]
async fn review_rejects_other_nodes_valid_evidence_in_serial_and_parallel_state() {
    for parallel in [false, true] {
        let f = Fixture::new();
        let _ = f.dir.path();
        f.edit(|v| {
            v["nodes"].as_array_mut().unwrap().truncate(2);
            v["final_command"] = "test -f left.txt".into();
        });
        let plan = f.plan();
        let worker = Writer::new();
        let state = if parallel {
            execute_with_limit(&plan, &f.options, worker.clone(), 2)
                .await
                .unwrap()
        } else {
            execute(&plan, &f.options, worker.clone()).await.unwrap()
        };
        assert_eq!(worker.count(), 2);
        assert!(
            review(&plan, &f.options.repo, &f.options.state_dir)
                .await
                .is_ok(),
            "healthy workflow cannot be reviewed (parallel={parallel})"
        );
        let mut substituted = state.clone();
        substituted
            .nodes
            .insert("first".into(), substituted.nodes["left"].clone());
        std::fs::write(
            f.options.state_dir.join("state.json"),
            serde_json::to_vec(&substituted).unwrap(),
        )
        .unwrap();
        assert!(f.state().accepted);
        assert!(
            review(&plan, &f.options.repo, &f.options.state_dir)
                .await
                .is_err(),
            "accepted other node's intact evidence (parallel={parallel})"
        );
        let mut swapped = state.clone();
        swapped
            .nodes
            .insert("first".into(), state.nodes["left"].clone());
        swapped
            .nodes
            .insert("left".into(), state.nodes["first"].clone());
        std::fs::write(
            f.options.state_dir.join("state.json"),
            serde_json::to_vec(&swapped).unwrap(),
        )
        .unwrap();
        assert!(
            review(&plan, &f.options.repo, &f.options.state_dir)
                .await
                .is_err(),
            "accepted swapped node evidence (parallel={parallel})"
        );
    }
}
