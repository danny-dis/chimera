use async_trait::async_trait;
use ghost_core::error::Result;
use ghost_core::runlog::Verdict;
use ghost_core::worker::{RuntimeId, WorkerRequest, WorkerResult};
use ghost_engine::slice::runner::{run, SliceRunnerConfig, SliceWorker};
use std::path::Path;
use std::process::Command;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

fn git(repo: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .expect("git command starts");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

struct PartialWorker;

#[async_trait]
impl SliceWorker for PartialWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        std::fs::write(req.workspace.join("first.txt"), "first\n")?;
        std::fs::write(req.workspace.join("second.txt"), "second\n")?;
        Ok(WorkerResult {
            exit_code: 0,
            final_message: Some("all criteria are done".into()),
            event_log: req.workspace.join("worker.ndjson"),
            usage: Default::default(),
        })
    }
}

struct CompleteWorker;

#[async_trait]
impl SliceWorker for CompleteWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        for name in ["first.txt", "second.txt", "third.txt"] {
            std::fs::write(req.workspace.join(name), format!("{name}\n"))?;
        }
        Ok(WorkerResult {
            exit_code: 0,
            final_message: Some("complete".into()),
            event_log: req.workspace.join("worker.ndjson"),
            usage: Default::default(),
        })
    }
}

struct RepairWorker {
    attempts: AtomicUsize,
}

#[async_trait]
impl SliceWorker for RepairWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        std::fs::write(req.workspace.join("first.txt"), "first\n")?;
        std::fs::write(req.workspace.join("second.txt"), "second\n")?;
        if self.attempts.fetch_add(1, Ordering::SeqCst) > 0 {
            std::fs::write(req.workspace.join("third.txt"), "third\n")?;
        }
        Ok(WorkerResult {
            exit_code: 0,
            final_message: Some("repair attempted".into()),
            event_log: req.workspace.join("worker.ndjson"),
            usage: Default::default(),
        })
    }
}

struct MutatingWorker;

#[async_trait]
impl SliceWorker for MutatingWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        for name in ["first.txt", "second.txt", "third.txt"] {
            std::fs::write(req.workspace.join(name), format!("{name}\n"))?;
        }
        Ok(WorkerResult {
            exit_code: 0,
            final_message: Some("candidate ready".into()),
            event_log: req.workspace.join("worker.ndjson"),
            usage: Default::default(),
        })
    }
}

struct SpecMutatingWorker {
    spec_path: std::path::PathBuf,
}

#[async_trait]
impl SliceWorker for SpecMutatingWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        std::fs::write(&self.spec_path, "changed after freeze\n")?;
        std::fs::write(req.workspace.join("first.txt"), "first\n")?;
        Ok(WorkerResult {
            exit_code: 0,
            final_message: Some("changed source input".into()),
            event_log: req.workspace.join("worker.ndjson"),
            usage: Default::default(),
        })
    }
}

#[tokio::test]
async fn generic_global_success_cannot_certify_unchecked_criteria() {
    let root = tempfile::tempdir().expect("fixture root");
    let repo = root.path().join("repo");
    std::fs::create_dir(&repo).expect("repo directory");
    git(&repo, &["init"]);
    git(&repo, &["config", "user.name", "Fixture"]);
    git(&repo, &["config", "user.email", "fixture@example.invalid"]);
    git(&repo, &["config", "commit.gpgsign", "false"]);
    std::fs::write(repo.join("README.md"), "fixture\n").expect("seed file");
    git(&repo, &["add", "README.md"]);
    git(&repo, &["commit", "-m", "fixture"]);

    let spec = root.path().join("spec.md");
    std::fs::write(
        &spec,
        "# Spec: Criterion gate\n\n## Goal\nCreate all declared outputs.\n\n## Acceptance Criteria\n- [ ] first.txt exists\n- [ ] second.txt exists\n- [ ] third.txt exists\n",
    )
    .expect("spec");
    std::fs::write(
        format!("{}.checks.json", spec.display()),
        r#"{
  "schema_version": 1,
  "policy_id": "fixture-policy",
  "checks": [
    {"criterion_id": "criterion-1", "criterion_text": "first.txt exists", "evaluator_id": "shell", "command": "[ -f first.txt ]"},
    {"criterion_id": "criterion-2", "criterion_text": "second.txt exists", "evaluator_id": "shell", "command": "[ -f second.txt ]"},
    {"criterion_id": "criterion-3", "criterion_text": "third.txt exists", "evaluator_id": "shell", "command": "[ -f third.txt ]"}
  ]
}"#,
    )
    .expect("check plan");

    let outcome = run(
        SliceRunnerConfig {
            repo,
            spec_path: spec,
            test_command: "true".into(),
            runtime: RuntimeId::Custom("partial".into()),
            branch_prefix: "ghost/".into(),
            runs_dir: root.path().join("runs"),
        },
        Arc::new(PartialWorker),
    )
    .await
    .expect("runner returns an outcome");

    assert_ne!(
        outcome.verdict,
        Verdict::Pass,
        "a generic global success must not certify an unchecked acceptance criterion"
    );
}

fn fixture() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let root = tempfile::tempdir().expect("fixture root");
    let repo = root.path().join("repo");
    std::fs::create_dir(&repo).expect("repo directory");
    git(&repo, &["init"]);
    git(&repo, &["config", "user.name", "Fixture"]);
    git(&repo, &["config", "user.email", "fixture@example.invalid"]);
    git(&repo, &["config", "commit.gpgsign", "false"]);
    std::fs::write(repo.join("README.md"), "fixture\n").expect("seed file");
    git(&repo, &["add", "README.md"]);
    git(&repo, &["commit", "-m", "fixture"]);
    let spec = root.path().join("spec.md");
    std::fs::write(
        &spec,
        "# Spec: Criterion gate\n\n## Goal\nCreate all declared outputs.\n\n## Acceptance Criteria\n- [ ] first.txt exists\n- [ ] second.txt exists\n- [ ] third.txt exists\n",
    )
    .expect("spec");
    (root, repo, spec)
}

fn write_valid_plan(spec: &Path, first_command: &str) {
    std::fs::write(
        format!("{}.checks.json", spec.display()),
        format!(
            r#"{{
  "schema_version": 1,
  "policy_id": "fixture-policy",
  "checks": [
    {{"criterion_id": "criterion-1", "criterion_text": "first.txt exists", "evaluator_id": "shell", "command": "{first_command}"}},
    {{"criterion_id": "criterion-2", "criterion_text": "second.txt exists", "evaluator_id": "shell", "command": "[ -f second.txt ]"}},
    {{"criterion_id": "criterion-3", "criterion_text": "third.txt exists", "evaluator_id": "shell", "command": "[ -f third.txt ]"}}
  ]
}}"#
        ),
    )
    .expect("check plan");
}

fn config(
    repo: std::path::PathBuf,
    spec_path: std::path::PathBuf,
    runs_dir: std::path::PathBuf,
) -> SliceRunnerConfig {
    SliceRunnerConfig {
        repo,
        spec_path,
        test_command: "true".into(),
        runtime: RuntimeId::Custom("fixture".into()),
        branch_prefix: "ghost/".into(),
        runs_dir,
    }
}

fn final_acceptance(runs_dir: &Path) -> String {
    let report = std::fs::read_dir(runs_dir)
        .expect("runs exist")
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.to_string_lossy().ends_with(".acceptance.json"))
        .expect("final acceptance report");
    std::fs::read_to_string(report).expect("acceptance report is readable")
}

#[tokio::test]
async fn missing_duplicate_unknown_text_mismatch_and_schema_plans_are_rejected_before_logs() {
    let invalid_plans = [
        None,
        Some(r#"{"schema_version": 2, "policy_id": "p", "checks": []}"#),
        Some(
            r#"{"schema_version": 1, "policy_id": "p", "checks": [{"criterion_id":"criterion-1","criterion_text":"first.txt exists","evaluator_id":"shell","command":"true"},{"criterion_id":"criterion-1","criterion_text":"second.txt exists","evaluator_id":"shell","command":"true"},{"criterion_id":"criterion-3","criterion_text":"third.txt exists","evaluator_id":"shell","command":"true"}]}"#,
        ),
        Some(
            r#"{"schema_version": 1, "policy_id": "p", "checks": [{"criterion_id":"criterion-1","criterion_text":"first.txt exists","evaluator_id":"shell","command":"true"},{"criterion_id":"criterion-2","criterion_text":"second.txt exists","evaluator_id":"shell","command":"true"},{"criterion_id":"criterion-9","criterion_text":"third.txt exists","evaluator_id":"shell","command":"true"}]}"#,
        ),
        Some(
            r#"{"schema_version": 1, "policy_id": "p", "checks": [{"criterion_id":"criterion-1","criterion_text":"first.txt exists","evaluator_id":"shell","command":"true"},{"criterion_id":"criterion-2","criterion_text":"different text","evaluator_id":"shell","command":"true"},{"criterion_id":"criterion-3","criterion_text":"third.txt exists","evaluator_id":"shell","command":"true"}]}"#,
        ),
    ];
    for plan in invalid_plans {
        let (root, repo, spec) = fixture();
        if let Some(plan) = plan {
            std::fs::write(format!("{}.checks.json", spec.display()), plan).expect("bad plan");
        }
        let runs = root.path().join("runs");
        let error = run(config(repo, spec, runs.clone()), Arc::new(CompleteWorker))
            .await
            .err()
            .expect("invalid sidecar must stop before durable state");
        assert!(error.to_string().contains("criterion check plan"));
        assert!(!runs.exists(), "invalid sidecar must not create a run log");
    }
}

#[tokio::test]
async fn bounded_repair_can_turn_a_real_failed_criterion_into_a_final_pass() {
    let (root, repo, spec) = fixture();
    write_valid_plan(&spec, "[ -f first.txt ]");
    let runs = root.path().join("runs");
    let outcome = run(
        config(repo, spec, runs.clone()),
        Arc::new(RepairWorker {
            attempts: AtomicUsize::new(0),
        }),
    )
    .await
    .expect("repair run returns outcome");
    assert_eq!(outcome.verdict, Verdict::Pass);
    assert!(final_acceptance(&runs).contains("\"status\": \"passed\""));
}

#[tokio::test]
async fn per_criterion_mutation_stops_the_next_criterion_and_cannot_pass() {
    let (root, repo, spec) = fixture();
    write_valid_plan(&spec, "printf mutate >> transient.txt");
    let runs = root.path().join("runs");
    let outcome = run(config(repo, spec, runs.clone()), Arc::new(MutatingWorker))
        .await
        .expect("mutation is an escalation, not a factory crash");
    assert_ne!(outcome.verdict, Verdict::Pass);
    let report = final_acceptance(&runs);
    assert!(report.contains("\"status\": \"failed\""));
    assert!(report.contains("criterion-2"));
    assert!(report.contains("unverified"));
}

#[tokio::test]
async fn frozen_input_mutation_and_commit_hook_failure_never_leave_final_pass() {
    let (root, repo, spec) = fixture();
    write_valid_plan(&spec, "[ -f first.txt ]");
    let runs = root.path().join("runs-input");
    let error = run(
        config(repo, spec.clone(), runs.clone()),
        Arc::new(SpecMutatingWorker {
            spec_path: spec.clone(),
        }),
    )
    .await
    .err()
    .expect("mutating the frozen spec must terminate the run");
    assert!(error.to_string().contains("original specification changed"));
    assert!(final_acceptance(&runs).contains("\"status\": \"failed\""));

    let (root, repo, spec) = fixture();
    write_valid_plan(&spec, "[ -f first.txt ]");
    let hooks = root.path().join("hooks");
    std::fs::create_dir(&hooks).expect("hooks directory");
    std::fs::write(hooks.join("pre-commit"), "#!/bin/sh\nexit 1\n").expect("failing hook");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            hooks.join("pre-commit"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    git(
        &repo,
        &["config", "core.hooksPath", hooks.to_string_lossy().as_ref()],
    );
    let runs = root.path().join("runs-hook");
    let error = run(config(repo, spec, runs.clone()), Arc::new(CompleteWorker))
        .await
        .err()
        .expect("commit hook must terminate candidate finalization");
    assert!(error.to_string().contains("Run log:"));
    assert!(final_acceptance(&runs).contains("\"status\": \"failed\""));
}

#[tokio::test]
async fn commit_hook_cannot_mutate_frozen_inputs_and_still_pass() {
    for mutate_plan in [false, true] {
        let (root, repo, spec) = fixture();
        write_valid_plan(&spec, "[ -f first.txt ]");
        let changed = if mutate_plan {
            std::path::PathBuf::from(format!("{}.checks.json", spec.display()))
        } else {
            spec.clone()
        };
        let quoted = changed
            .to_string_lossy()
            .replace('\\', "/")
            .replace('\'', "'\\''");
        let hooks = root.path().join("hooks");
        std::fs::create_dir(&hooks).unwrap();
        std::fs::write(
            hooks.join("pre-commit"),
            format!("#!/bin/sh\nprintf 'weakened after checks\\n' > '{quoted}'\nexit 0\n"),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(
                hooks.join("pre-commit"),
                std::fs::Permissions::from_mode(0o755),
            )
            .unwrap();
        }
        git(
            &repo,
            &["config", "core.hooksPath", hooks.to_str().unwrap()],
        );
        let runs = root.path().join("runs");
        let result = run(config(repo, spec, runs.clone()), Arc::new(CompleteWorker)).await;
        let error = result
            .err()
            .expect("a finalization hook changed frozen input yet the job was accepted");
        assert!(error.to_string().contains(if mutate_plan {
            "criterion check plan changed"
        } else {
            "original specification changed"
        }));
        assert!(final_acceptance(&runs).contains("\"status\": \"failed\""));
    }
}
