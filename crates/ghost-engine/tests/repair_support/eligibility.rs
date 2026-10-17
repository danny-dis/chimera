use super::RepairWorker;
use crate::workflow_support;
use ghost_engine::workflow::{execute, execute_with_limit, NodeState, RunOptions};

#[tokio::test]
async fn missing_failed_archive_stops_before_repair_dispatch() {
    let f = crate::repair_fixture(2);
    let runs = f
        .options
        .state_dir
        .join("runs")
        .to_string_lossy()
        .replace('\\', "/");
    f.edit(|v| {
        v["nodes"][0]["test_command"] = format!(
            "for patch in '{runs}/'*.attempt-1.worker.patch; do if test -f \"$patch\"; then rm \"$patch\"; fi; done; exit 7"
        ).into();
    });
    let worker = RepairWorker::new(99, None);
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(
        worker.count(),
        1,
        "missing attempt evidence authorized repair"
    );
    assert!(matches!(
        f.state().nodes["first"],
        NodeState::Unknown { .. }
    ));
    let scheduled = std::fs::read_dir(f.options.state_dir.join("runs"))
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|e| e == "ndjson"))
        .any(|entry| {
            std::fs::read_to_string(entry.path())
                .unwrap()
                .lines()
                .any(|line| {
                    serde_json::from_str::<serde_json::Value>(line).unwrap()["kind"]
                        == "repair_scheduled"
                })
        });
    assert!(
        !scheduled,
        "repair was scheduled without its failed-attempt archive"
    );
}

#[tokio::test]
async fn integration_guard_uncertainty_stops_before_regression_and_keeps_fence() {
    let f = crate::repair_fixture(2);
    let marker = f.dir.path().join("integration-global-was-run");
    let spec = f.plan().nodes[0].spec.clone();
    let checks = std::path::PathBuf::from(format!("{}.checks.json", spec.display()));
    let mut plan: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&checks).unwrap()).unwrap();
    plan["checks"][0]["command"] = "if git diff --cached --quiet; then lock=$(git rev-parse --git-path index).lock; printf guard > \"$lock\"; fi; test -f first.txt".into();
    std::fs::write(&checks, serde_json::to_vec(&plan).unwrap()).unwrap();
    f.edit(|v| {
        v["nodes"][0]["test_command"] = format!(
            "if git diff --cached --quiet; then printf invoked > '{}'; fi; test -f first.txt",
            marker.to_string_lossy().replace('\\', "/")
        )
        .into();
    });
    let worker = RepairWorker::new(1, None);
    assert!(execute_with_limit(&f.plan(), &f.options, worker.clone(), 2)
        .await
        .is_err());
    assert!(
        !marker.exists(),
        "integration regression ran after guard uncertainty"
    );
    assert!(matches!(
        f.state().nodes["first"],
        NodeState::Unknown { .. }
    ));
    assert_eq!(f.state().current_repo, f.state().origin_repo);
    let alternate = RunOptions {
        repo: f.options.repo.clone(),
        state_dir: f.dir.path().join("alternate"),
        runtime: f.options.runtime.clone(),
    };
    assert!(execute_with_limit(&f.plan(), &alternate, worker.clone(), 2)
        .await
        .is_err());
    assert_eq!(
        worker.count(),
        1,
        "integration uncertainty released execution authority"
    );
    let integrations = f.options.state_dir.join("integrations");
    for entry in std::fs::read_dir(integrations).unwrap() {
        let repo = entry.unwrap().path().join("candidate");
        let lock = workflow_support::git(&repo, &["rev-parse", "--git-path", "index"]);
        let path = repo.join(format!("{lock}.lock"));
        if path.exists() {
            std::fs::remove_file(path).unwrap();
        }
    }
}
