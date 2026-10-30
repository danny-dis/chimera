use async_trait::async_trait;
use ghost_core::error::Result;
use ghost_core::runlog::Verdict;
use ghost_core::worker::{RuntimeId, WorkerRequest, WorkerResult};
use ghost_engine::slice::runner::{run, SliceRunnerConfig, SliceWorker};
use ghost_engine::slice::specparse;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

fn parse_text(text: &str) -> Result<ghost_core::spec::NLSpec> {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("spec.md");
    std::fs::write(&path, text).unwrap();
    let parsed = specparse::parse(&path);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    parsed
}

const BASE: &str = "# Spec: Delivery\n## Goal\nCreate result.txt.\n## Acceptance Criteria\n- [ ] result.txt exists\n";

#[test]
fn unknown_sections_and_preamble_reach_constraints() {
    let text = format!("Keep the deployment offline.\n{BASE}\n## Constraints\n- Bind only loopback.\n## Security requirements\nNever publish private input.\n### Nested detail\nRetain data after restart.\n");
    let parsed = parse_text(&text).unwrap();
    for required in [
        "Keep the deployment offline.",
        "## Constraints",
        "Bind only loopback.",
        "## Security requirements",
        "Never publish private input.",
        "### Nested detail",
        "Retain data after restart.",
    ] {
        assert!(
            parsed.constraints.iter().any(|c| c.contains(required)),
            "lost: {required}"
        );
    }
    assert_eq!(parsed.acceptance_criteria, ["result.txt exists"]);
}

#[test]
fn fenced_markdown_does_not_redefine_spec_sections() {
    for fence in ["```markdown", "~~~markdown"] {
        let close = &fence[..3];
        let text = format!("{BASE}\n## Context\n{fence}\n# Spec: quoted original\n## Acceptance Criteria\n- [ ] Example, not a new criterion.\n{close}\nKeep the actual contract.\n");
        let parsed = parse_text(&text).unwrap();
        assert_eq!(parsed.acceptance_criteria, ["result.txt exists"]);
        assert!(parsed
            .constraints
            .iter()
            .any(|c| c.contains("## Acceptance Criteria")));
        assert!(parsed
            .constraints
            .iter()
            .any(|c| c.contains("Example, not a new criterion.")));
        assert!(parsed
            .constraints
            .iter()
            .any(|c| c.contains("Keep the actual contract.")));
    }
}

#[test]
fn duplicate_authoritative_sections_are_refused() {
    for section in ["## Goal", "## Acceptance Criteria", "# Spec: Another title"] {
        let error = parse_text(&format!("{BASE}\n{section}\nA second contract.\n")).unwrap_err();
        assert!(error.to_string().contains("Duplicate"), "{error}");
    }
    for section in ["## Context", "## Out of Scope"] {
        let error =
            parse_text(&format!("{BASE}\n{section}\nFirst.\n{section}\nSecond.\n")).unwrap_err();
        assert!(error.to_string().contains("Duplicate"), "{error}");
    }
}

#[test]
fn inline_backticks_are_not_an_unclosed_fence() {
    let parsed = parse_text(&format!("{BASE}\n## Context\n```literal```\n")).unwrap();
    assert!(parsed.constraints.iter().any(|c| c == "```literal```"));
}

#[test]
fn fenced_out_of_scope_examples_remain_excluded() {
    let parsed = parse_text(&format!(
        "{BASE}\n## Out of Scope\n```text\n- Add remote uploads.\n```\n"
    ))
    .unwrap();
    assert!(parsed
        .constraints
        .iter()
        .any(|c| c == "OUT OF SCOPE: - Add remote uploads."));
    assert!(!parsed
        .constraints
        .iter()
        .any(|c| c == "- Add remote uploads."));
}

#[test]
fn unclosed_fence_is_refused_instead_of_hiding_later_requirements() {
    let error =
        parse_text(&format!("{BASE}\n## Context\n```text\nUnclosed example.\n")).unwrap_err();
    assert!(error.to_string().contains("Unclosed"), "{error}");
}

#[test]
fn longer_fences_and_quoted_headings_preserve_original_content() {
    let text = format!("{BASE}\n## Context\n````markdown\n```\n## Acceptance Criteria\n```\n````\n> ## Constraints\n> No network.\n");
    let parsed = parse_text(&text).unwrap();
    assert_eq!(parsed.acceptance_criteria, ["result.txt exists"]);
    assert!(parsed
        .constraints
        .iter()
        .any(|c| c.contains("> No network.")));
    assert!(parsed
        .constraints
        .iter()
        .any(|c| c == "## Acceptance Criteria"));
}

struct PromptWorker(Arc<Mutex<Vec<String>>>);

#[async_trait]
impl SliceWorker for PromptWorker {
    async fn execute(&self, request: WorkerRequest) -> Result<WorkerResult> {
        self.0.lock().unwrap().push(request.prompt);
        std::fs::write(request.workspace.join("result.txt"), "delivered\n")?;
        Ok(WorkerResult {
            exit_code: 0,
            final_message: Some("candidate ready".into()),
            event_log: request.workspace.join("worker.ndjson"),
            usage: Default::default(),
        })
    }
}

fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[tokio::test]
async fn native_worker_receives_preserved_requirements() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    git(&repo, &["init"]);
    git(&repo, &["config", "user.name", "Fixture"]);
    git(&repo, &["config", "user.email", "fixture@example.invalid"]);
    git(&repo, &["config", "commit.gpgsign", "false"]);
    std::fs::write(repo.join("README.md"), "fixture\n").unwrap();
    git(&repo, &["add", "README.md"]);
    git(&repo, &["commit", "-m", "fixture"]);
    let spec = root.path().join("spec.md");
    let content = format!("{BASE}\n## Constraints\nNever publish private input.\n## Context and constraints\nKeep data after restart.\n## Out of Scope\n```text\n- Add remote uploads.\n```\n");
    std::fs::write(&spec, &content).unwrap();
    std::fs::write(
        format!("{}.checks.json", spec.display()),
        r#"{"schema_version":1,"policy_id":"fixture","checks":[{"criterion_id":"criterion-1","criterion_text":"result.txt exists","evaluator_id":"shell","command":"test -f result.txt"}]}"#,
    ).unwrap();
    let prompts = Arc::new(Mutex::new(Vec::new()));
    let outcome = run(
        SliceRunnerConfig {
            repo,
            spec_path: spec.clone(),
            test_command: "test -f result.txt".into(),
            runtime: RuntimeId::Custom("prompt-proof".into()),
            branch_prefix: "ghost/".into(),
            runs_dir: root.path().join("runs"),
        },
        Arc::new(PromptWorker(prompts.clone())),
    )
    .await
    .unwrap();
    assert_eq!(outcome.verdict, Verdict::Pass);
    let prompts = prompts.lock().unwrap();
    assert_eq!(prompts.len(), 1);
    for required in [
        "Never publish private input.",
        "Keep data after restart.",
        "OUT OF SCOPE: - Add remote uploads.",
    ] {
        assert!(
            prompts[0].contains(required),
            "worker prompt lost {required}"
        );
    }
    assert_eq!(std::fs::read_to_string(spec).unwrap(), content);
}
