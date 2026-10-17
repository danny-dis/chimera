use super::RepairWorker;
use ghost_engine::workflow::{execute, NodeState};

#[tokio::test]
async fn criterion_guard_failure_cannot_be_hidden_by_later_checks() {
    let f = crate::repair_fixture(2);
    let marker = f.dir.path().join("global-was-run");
    let spec = f.plan().nodes[0].spec.clone();
    let checks = std::path::PathBuf::from(format!("{}.checks.json", spec.display()));
    let mut plan: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&checks).unwrap()).unwrap();
    plan["checks"][0]["command"] = "if test \"$(cat first.txt)\" = wrong; then tree=$(git write-tree); parent=$(git rev-parse HEAD); commit=$(printf 'guard probe' | git commit-tree \"$tree\" -p \"$parent\"); git update-ref HEAD \"$commit\"; fi; test -f first.txt".into();
    std::fs::write(&checks, serde_json::to_vec(&plan).unwrap()).unwrap();
    f.edit(|v| {
        v["nodes"][0]["test_command"] = format!("printf invoked > '{}'; if test \"$(cat first.txt)\" = wrong; then git update-ref HEAD HEAD^; exit 1; fi; true", marker.to_string_lossy().replace('\\', "/")).into();
    });
    let worker = RepairWorker::new(2, None);
    assert!(
        execute(&f.plan(), &f.options, worker.clone())
            .await
            .is_err(),
        "guard failure was repaired as an ordinary test failure"
    );
    assert_eq!(
        worker.count(),
        1,
        "uncertain criterion verification authorized another worker"
    );
    assert!(
        !marker.exists(),
        "global checks ran after criterion guard failure"
    );
    assert!(matches!(
        f.state().nodes["first"],
        NodeState::Unknown { .. }
    ));
}
