use super::RepairWorker;
use ghost_engine::workflow::{execute, NodeState, RunOptions};

async fn interrupted_checker(criterion: bool) {
    let f = crate::repair_fixture(2);
    let marker = f.dir.path().join("global-was-run");
    if criterion {
        let spec = f.plan().nodes[0].spec.clone();
        let checks = std::path::PathBuf::from(format!("{}.checks.json", spec.display()));
        let mut plan: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&checks).unwrap()).unwrap();
        plan["checks"][0]["command"] = "kill -TERM $$".into();
        std::fs::write(&checks, serde_json::to_vec(&plan).unwrap()).unwrap();
        f.edit(|v| {
            v["nodes"][0]["test_command"] = format!(
                "printf invoked > '{}'; exit 7",
                marker.to_string_lossy().replace('\\', "/")
            )
            .into();
        });
    } else {
        f.edit(|v| {
            v["nodes"][0]["test_command"] = "kill -TERM $$".into();
        });
    }
    let worker = RepairWorker::new(99, None);
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 1, "interrupted checker authorized repair");
    assert!(
        !marker.exists(),
        "global check ran after interrupted criterion"
    );
    assert!(matches!(
        f.state().nodes["first"],
        NodeState::Unknown { .. }
    ));
    let alternate = RunOptions {
        repo: f.options.repo.clone(),
        state_dir: f.dir.path().join("alternate"),
        runtime: f.options.runtime.clone(),
    };
    assert!(execute(&f.plan(), &alternate, worker.clone())
        .await
        .is_err());
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn interrupted_criterion_is_unknown_not_repairable() {
    interrupted_checker(true).await;
}

#[tokio::test]
async fn interrupted_regression_is_unknown_not_repairable() {
    interrupted_checker(false).await;
}

#[tokio::test]
async fn ordinary_high_nonzero_shell_exit_remains_repairable() {
    let f = crate::repair_fixture(1);
    f.edit(|v| {
        v["nodes"][0]["test_command"] =
            "if test \"$(cat first.txt)\" != right; then exit 143; fi".into();
    });
    let worker = RepairWorker::new(2, None);
    assert!(
        execute(&f.plan(), &f.options, worker.clone())
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(worker.count(), 2);
}
