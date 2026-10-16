mod workflow_support;
use ghost_engine::workflow::{execute, step, NodeState};
use workflow_support::{Fixture, Writer};

fn single() -> Fixture {
    let f = Fixture::new();
    let _retained_root = f.dir.path();
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(1);
        v["final_command"] = "test -f first.txt".into();
    });
    f
}

#[tokio::test]
async fn review_mutated_validated_plan_is_rejected_before_execution() {
    let f = single();
    let mut plan = f.plan();
    plan.nodes.clear();
    plan.final_command = "true".into();
    let worker = Writer::new();
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(worker.count(), 0);
}

#[tokio::test]
async fn review_stale_state_cannot_clear_unresolved_attempt_marker() {
    let f = single();
    let plan = f.plan();
    let mut worker = Writer::new();
    std::sync::Arc::get_mut(&mut worker).unwrap().hang = true;
    let stale;
    {
        let run = execute(&plan, &f.options, worker.clone());
        tokio::pin!(run);
        tokio::select! {
            result = &mut run => panic!("unexpected {result:?}"),
            _ = worker.started.notified() => {},
        }
        let mut state = f.state();
        state.nodes.insert("first".into(), NodeState::Pending);
        stale = serde_json::to_vec(&state).unwrap();
    }
    std::fs::write(f.options.state_dir.join("state.json"), stale).unwrap();
    let next = Writer::new();
    assert!(execute(&plan, &f.options, next.clone()).await.is_err());
    assert_eq!(next.count(), 0);
}

#[tokio::test]
async fn review_missing_criterion_output_invalidates_resume() {
    let f = single();
    let worker = Writer::new();
    let state = step(&f.plan(), &f.options, worker.clone()).await.unwrap();
    let NodeState::Accepted { run_log, .. } = &state.nodes["first"] else {
        panic!("not accepted")
    };
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(run_log.with_extension("acceptance.json")).unwrap())
            .unwrap();
    std::fs::remove_file(report["checks"][0]["output_ref"].as_str().unwrap()).unwrap();
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn review_missing_final_output_invalidates_accepted_fast_path() {
    let f = single();
    let worker = Writer::new();
    execute(&f.plan(), &f.options, worker.clone())
        .await
        .unwrap();
    std::fs::remove_file(f.options.state_dir.join("final.stdout")).unwrap();
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 1);
}
