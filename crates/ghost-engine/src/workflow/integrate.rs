use super::{candidate, Node, NodeState, Plan, WorkflowState};
use crate::slice::{acceptance::AcceptanceGate, shell, specparse, testrunner};
use ghost_core::{
    error::{Error, Result},
    runlog::Verdict,
};
use std::path::Path;

pub(super) async fn candidate(
    plan: &Plan,
    state: &WorkflowState,
    node: &Node,
    source: &NodeState,
    root: &Path,
) -> Result<WorkflowState> {
    let NodeState::Accepted {
        attempt,
        commit: source_commit,
        ..
    } = source
    else {
        return Err(Error::Validation(
            "integration requires qualified source".into(),
        ));
    };
    plan.ensure_unchanged()?;
    candidate::validate_checkpoints(state).await?;
    let proof = root.join("integrations").join(attempt.to_string());
    let mut source_state = state.clone();
    source_state.contract["execution"] = serde_json::Value::Null;
    source_state.nodes.insert(node.id.clone(), source.clone());
    candidate::validate_checkpoints(&source_state).await?;
    std::fs::create_dir_all(proof.parent().unwrap())?;
    std::fs::create_dir(&proof)?;
    let path = proof.join("candidate");
    let text = path.to_string_lossy();
    let repo = std::path::PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text));
    candidate::git(
        &state.current_repo,
        &[
            "worktree",
            "add",
            "--detach",
            &repo.to_string_lossy(),
            &state.current_commit,
        ],
    )
    .await?;
    candidate::git(&repo, &["cherry-pick", "--no-commit", source_commit]).await?;
    let expected_tree = candidate::git(&repo, &["write-tree"]).await?;
    let envs = [
        ("GIT_AUTHOR_NAME", "ghost-factory"),
        ("GIT_AUTHOR_EMAIL", "ghost@factory.local"),
        ("GIT_COMMITTER_NAME", "ghost-factory"),
        ("GIT_COMMITTER_EMAIL", "ghost@factory.local"),
    ];
    let out = shell::git_env(
        &repo,
        &[
            "commit",
            "-m",
            &format!("ghost: integrate {} ({attempt})", node.id),
        ],
        &envs,
    )
    .await?;
    if !out.status.success() {
        return Err(Error::Repository(format!(
            "integration commit failed: {}",
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    let commit = candidate::git(&repo, &["rev-parse", "HEAD"]).await?;
    candidate::unchanged(&repo, &commit).await?;
    if candidate::git(&repo, &["rev-parse", "HEAD^@"]).await? != state.current_commit
        || candidate::git(&repo, &["rev-parse", "HEAD^{tree}"]).await? != expected_tree
    {
        return Err(Error::Repository(
            "integration hooks changed parent or tree".into(),
        ));
    }
    let mut integrated = state.clone();
    integrated.nodes.insert(node.id.clone(), source.clone());
    for (index, checked) in plan.nodes.iter().enumerate() {
        let NodeState::Accepted {
            attempt: original_attempt,
            ..
        } = integrated.nodes[&checked.id].clone()
        else {
            continue;
        };
        plan.ensure_unchanged()?;
        candidate::unchanged(&repo, &commit).await?;
        let log = proof.join(format!("{index}.ndjson"));
        std::fs::write(
            &log,
            format!(
                "{}\n",
                serde_json::json!({
                    "kind": "integration_requalification", "node": checked.id,
                    "prior_checkpoint": state.nodes[&checked.id], "qualified_source": source,
                    "parent": state.current_commit, "commit": commit, "tree": expected_tree,
                })
            ),
        )?;
        let spec = specparse::parse(&checked.spec)?;
        let gate = AcceptanceGate::freeze(&checked.spec, &spec, &commit)?;
        gate.persist_contract(&log)?;
        let assessment = gate
            .assess_with_completion(&repo, &expected_tree, &log, 1, plan.repair.is_some())
            .await?;
        if plan.repair.is_some() {
            if let Err(error) = assessment.ensure_completed() {
                gate.write_final_report(&log, 1, Some(&assessment), false, error.to_string())?;
                return Err(error);
            }
        }
        candidate::unchanged(&repo, &commit).await?;
        let (regression, completed) =
            testrunner::run_tests_observed(&repo, &checked.test_command).await?;
        std::fs::write(
            log.with_extension("regression.txt"),
            &regression.output_tail,
        )?;
        if plan.repair.is_some() && !completed {
            let reason =
                "integration regression checker terminated abnormally; inspection required";
            gate.write_final_report(&log, 1, Some(&assessment), false, reason)?;
            return Err(Error::Execution(reason.into()));
        }
        candidate::unchanged(&repo, &commit).await?;
        gate.ensure_unchanged()?;
        let passed = gate.all_criteria_pass(&assessment.evidence, &expected_tree)
            && gate.output_refs_exist(&assessment)
            && regression.verdict == Verdict::Pass;
        gate.write_final_report(
            &log,
            1,
            Some(&assessment),
            passed,
            "independent combined-tree criterion and regression requalification",
        )?;
        if !passed {
            return Err(Error::Validation(format!(
                "combined-tree requalification failed for {}; retained evidence {}",
                checked.id,
                log.display()
            )));
        }
        integrated.nodes.insert(
            checked.id.clone(),
            NodeState::Accepted {
                attempt: original_attempt,
                commit: commit.clone(),
                repo: repo.clone(),
                run_log: log,
            },
        );
    }
    integrated.current_repo = repo;
    integrated.current_commit = commit;
    plan.ensure_unchanged()?;
    candidate::validate_checkpoints(state).await?;
    candidate::validate_checkpoints(&integrated).await?;
    Ok(integrated)
}
