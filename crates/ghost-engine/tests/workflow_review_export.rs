mod workflow_support;

use ghost_engine::workflow::{execute, review, NodeState};
use workflow_support::{git, Fixture, Writer};

fn single() -> Fixture {
    let f = Fixture::new();
    let _ = f.dir.path();
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(1);
        v["final_command"] = "test -f first.txt".into();
    });
    f
}

#[tokio::test]
async fn accepted_resume_does_not_refresh_the_candidate_index() {
    let f = single();
    let worker = Writer::new();
    let state = execute(&f.plan(), &f.options, worker.clone())
        .await
        .unwrap();
    assert!(f.state().accepted);
    let index = state.current_repo.join(git(
        &state.current_repo,
        &["rev-parse", "--git-path", "index"],
    ));
    let before = std::fs::read(&index).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(30));
    let tracked = state.current_repo.join("first.txt");
    let bytes = std::fs::read(&tracked).unwrap();
    std::fs::write(&tracked, bytes).unwrap();
    execute(&f.plan(), &f.options, worker.clone())
        .await
        .unwrap();
    assert_eq!(worker.count(), 1);
    assert_eq!(
        std::fs::read(&index).unwrap(),
        before,
        "read-only accepted checkpoint validation refreshed the Git index"
    );
    let origin_index = f
        .options
        .repo
        .join(git(&f.options.repo, &["rev-parse", "--git-path", "index"]));
    let origin_before = std::fs::read(&origin_index).unwrap();
    let readme = f.options.repo.join("README.md");
    std::fs::write(&readme, std::fs::read(&readme).unwrap()).unwrap();
    review(&f.plan(), &f.options.repo, &f.options.state_dir)
        .await
        .unwrap();
    assert_eq!(
        std::fs::read(index).unwrap(),
        before,
        "review refreshed candidate index"
    );
    assert_eq!(
        std::fs::read(origin_index).unwrap(),
        origin_before,
        "review refreshed origin index"
    );
}

#[tokio::test]
async fn review_exports_exact_patch_without_replaying_work_or_changing_state() {
    let f = single();
    let worker = Writer::new();
    let plan = f.plan();
    let state = execute(&plan, &f.options, worker.clone()).await.unwrap();
    let state_path = f.options.state_dir.join("state.json");
    let before = std::fs::read(&state_path).unwrap();
    let packet = review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .unwrap();
    assert!(packet.human_review_required);
    assert!(!packet.verification_rerun);
    assert_eq!(packet.base_commit, state.base_commit);
    assert_eq!(packet.candidate_commit, state.current_commit);
    assert_eq!(packet.changed_paths, ["first.txt"]);
    assert_eq!(
        packet.candidate_tree,
        git(&state.current_repo, &["rev-parse", "HEAD^{tree}"])
    );
    assert!(String::from_utf8_lossy(&packet.patch_bytes).contains("+first"));
    assert_eq!(std::fs::read(state_path).unwrap(), before);
    assert_eq!(worker.count(), 1);
    assert_eq!(
        git(&f.options.repo, &["rev-parse", "HEAD"]),
        state.base_commit
    );
}

#[tokio::test]
async fn review_rejects_unfinished_or_inconsistent_state_and_missing_evidence() {
    let f = single();
    let plan = f.plan();
    let state = execute(&plan, &f.options, Writer::new()).await.unwrap();
    let path = f.options.state_dir.join("state.json");
    let original = std::fs::read(&path).unwrap();
    let attempt = ghost_core::ids::JobId::new();
    for status in [
        NodeState::Pending,
        NodeState::Running { attempt },
        NodeState::Unknown {
            attempt,
            reason: "uncertain".into(),
        },
        NodeState::Failed {
            attempt,
            reason: "failed".into(),
        },
    ] {
        let mut invalid = state.clone();
        invalid.nodes.insert("first".into(), status);
        std::fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        assert!(review(&plan, &f.options.repo, &f.options.state_dir)
            .await
            .is_err());
    }
    for mutation in ["partial", "aborted", "schema", "identity"] {
        let mut invalid = state.clone();
        match mutation {
            "partial" => invalid.accepted = false,
            "aborted" => invalid.aborted = Some("contained".into()),
            "schema" => invalid.schema_version = 2,
            "identity" => invalid.current_commit = "HEAD".into(),
            _ => unreachable!(),
        }
        std::fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        assert!(
            review(&plan, &f.options.repo, &f.options.state_dir)
                .await
                .is_err(),
            "accepted {mutation}"
        );
    }
    std::fs::write(&path, original).unwrap();
    let NodeState::Accepted { run_log, .. } = &state.nodes["first"] else {
        panic!("not accepted")
    };
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(run_log.with_extension("acceptance.json")).unwrap())
            .unwrap();
    let output = std::path::Path::new(report["checks"][0]["output_ref"].as_str().unwrap());
    let saved = std::fs::read(output).unwrap();
    std::fs::remove_file(output).unwrap();
    assert!(review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .is_err());
    std::fs::write(output, saved).unwrap();
    std::fs::remove_file(f.options.state_dir.join("final.stdout")).unwrap();
    assert!(review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .is_err());
}

#[tokio::test]
async fn review_respects_existing_owners_and_unresolved_effects_without_clearing_them() {
    let f = single();
    let plan = f.plan();
    execute(&plan, &f.options, Writer::new()).await.unwrap();
    let common = std::path::PathBuf::from(git(
        &f.options.repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ));
    for path in [
        common.join("ghost-workflow.lock"),
        f.options.state_dir.join("owner.lock"),
    ] {
        let owner = std::fs::File::options()
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        owner.try_lock().unwrap();
        assert!(review(&plan, &f.options.repo, &f.options.state_dir)
            .await
            .is_err());
        drop(owner);
        assert!(path.is_file());
    }
    let marker = common.join("ghost-workflow-pending.json");
    std::fs::write(&marker, "unresolved evidence").unwrap();
    assert!(review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .is_err());
    assert_eq!(
        std::fs::read_to_string(marker).unwrap(),
        "unresolved evidence"
    );
}

#[tokio::test]
async fn review_rejects_dirty_candidates_and_changed_plans_without_running_checks() {
    let f = single();
    let plan = f.plan();
    let state = execute(&plan, &f.options, Writer::new()).await.unwrap();
    std::fs::write(state.current_repo.join("untracked.txt"), "unexpected").unwrap();
    assert!(review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .is_err());
    std::fs::remove_file(state.current_repo.join("untracked.txt")).unwrap();
    f.edit(|v| v["final_command"] = "true".into());
    assert!(review(&f.plan(), &f.options.repo, &f.options.state_dir)
        .await
        .is_err());
    let mut changed = plan;
    changed.final_command = "true".into();
    assert!(review(&changed, &f.options.repo, &f.options.state_dir)
        .await
        .is_err());
}
