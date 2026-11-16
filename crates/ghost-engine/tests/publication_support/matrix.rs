use crate::{publication_support::*, workflow_support::Writer};
use ghost_core::ids::JobId;
use ghost_engine::workflow::{execute, execute_with_limit};
use serde_json::json;

#[tokio::test]
async fn publication_success_and_accepted_resume_preserve_all_original_evidence() {
    let f = fixture("good");
    let worker = Writer::new();
    let plan = f.plan();
    assert!(
        execute(&plan, &f.options, worker.clone())
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(ledger(&f)["outcome"]["status"], "accepted");
    assert!(!marker(&f).exists());
    let before = snapshot(&f.options.state_dir);
    assert!(
        execute(&plan, &f.options, worker.clone())
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(snapshot(&f.options.state_dir), before);
    assert_eq!(
        std::fs::read(f.dir.path().join("final-calls")).unwrap(),
        b"x"
    );
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn final_accepted_unaccepted_checkpoint_resumes_without_final_command() {
    let f = fixture("good");
    let worker = Writer::new();
    completed_unaccepted(&f, worker.clone()).await;
    assert!(!f.dir.path().join("final-calls").exists());
    assert!(
        execute(&f.plan(), &f.options, worker.clone())
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(ledger(&f)["outcome"]["status"], "accepted");
    assert!(
        !f.dir.path().join("final-calls").exists(),
        "final_command replayed"
    );
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn already_accepted_missing_publication_authority_is_never_recreated() {
    let f = fixture("good");
    let worker = Writer::new();
    let mut state = completed_unaccepted(&f, worker.clone()).await;
    state.accepted = true;
    save_state(&f, &state);
    let before = snapshot(&f.options.state_dir);
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert_eq!(snapshot(&f.options.state_dir), before);
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn running_publication_becomes_unknown_without_republishing_or_releasing_marker() {
    let f = fixture("good");
    let worker = Writer::new();
    let plan = f.plan();
    execute(&plan, &f.options, worker.clone()).await.unwrap();
    let directory = attempt_dir(&f);
    let attempt = directory.file_name().unwrap().to_str().unwrap();
    let mut value = ledger(&f);
    value["outcome"] = json!({"status":"running","attempt":attempt});
    std::fs::write(
        f.options.state_dir.join("publication-state.json"),
        serde_json::to_vec(&value).unwrap(),
    )
    .unwrap();
    std::fs::write(
        marker(&f),
        serde_json::to_vec(
            &json!({"state_dir":f.options.state_dir.canonicalize().unwrap(),"attempt":attempt}),
        )
        .unwrap(),
    )
    .unwrap();
    let marker_bytes = std::fs::read(marker(&f)).unwrap();
    let published = std::fs::read(directory.join("published.once")).unwrap();
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(ledger(&f)["outcome"]["status"], "unknown");
    assert_eq!(std::fs::read(marker(&f)).unwrap(), marker_bytes);
    assert_eq!(
        std::fs::read(directory.join("published.once")).unwrap(),
        published
    );
    let before = snapshot(&f.options.state_dir);
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(snapshot(&f.options.state_dir), before);
    assert!(f.state().accepted);
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn accepted_resume_refuses_each_missing_or_changed_original_evidence_file() {
    let f = fixture("good");
    let worker = Writer::new();
    let plan = f.plan();
    execute(&plan, &f.options, worker.clone()).await.unwrap();
    let mut paths = [
        "publication-request.json",
        "publication-state.json",
        "publication-receipt.json",
        "final.stdout",
        "final.stderr",
    ]
    .map(|name| f.options.state_dir.join(name))
    .to_vec();
    paths.extend(
        [
            "qualification.json",
            "readback.json",
            "helper.stdout",
            "helper.stderr",
            "helper.capture.json",
        ]
        .map(|name| attempt_dir(&f).join(name)),
    );
    for path in paths {
        let original = std::fs::read(&path).unwrap();
        for missing in [false, true] {
            if missing {
                std::fs::remove_file(&path).unwrap();
            } else {
                std::fs::write(&path, b"changed").unwrap();
            }
            assert!(
                execute(&plan, &f.options, worker.clone()).await.is_err(),
                "admitted {} missing={missing}",
                path.display()
            );
            std::fs::write(&path, &original).unwrap();
        }
    }
    assert!(
        execute(&plan, &f.options, worker.clone())
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn accepted_publication_never_releases_a_foreign_attempt_marker() {
    let f = fixture("good");
    let worker = Writer::new();
    let plan = f.plan();
    execute(&plan, &f.options, worker.clone()).await.unwrap();
    let foreign = serde_json::to_vec(
        &json!({"state_dir":f.options.state_dir.canonicalize().unwrap(),"attempt":JobId::new()}),
    )
    .unwrap();
    std::fs::write(marker(&f), &foreign).unwrap();
    assert!(execute(&plan, &f.options, worker.clone()).await.is_err());
    assert_eq!(std::fs::read(marker(&f)).unwrap(), foreign);
    assert!(f.state().accepted);
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn wrong_target_helper_result_remains_unknown_not_accepted() {
    let f = fixture("wrong-target");
    let worker = Writer::new();
    assert!(execute(&f.plan(), &f.options, worker.clone())
        .await
        .is_err());
    assert!(f.state().accepted);
    assert_eq!(ledger(&f)["outcome"]["status"], "unknown");
    assert!(marker(&f).is_file());
    assert!(!f
        .options
        .state_dir
        .join("publication-receipt.json")
        .exists());
    assert_eq!(worker.count(), 1);
}

#[tokio::test]
async fn two_worker_execution_contract_can_finish_and_verify_publication() {
    let f = fixture("good");
    let worker = Writer::new();
    let plan = f.plan();
    let state = execute_with_limit(&plan, &f.options, worker.clone(), 2)
        .await
        .unwrap();
    assert_eq!(
        state.contract["execution"],
        json!({"max_workers":2,"integration_checks":1})
    );
    assert_eq!(ledger(&f)["outcome"]["status"], "accepted");
    assert!(
        execute_with_limit(&plan, &f.options, worker.clone(), 2)
            .await
            .unwrap()
            .accepted
    );
    assert_eq!(worker.count(), 1);
}
