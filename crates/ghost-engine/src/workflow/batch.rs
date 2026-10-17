use super::{
    candidate, integrate, journal::Journal, Node, NodeState, Plan, RunOptions, WorkflowState,
};
use crate::slice::runner::{self, SliceRunnerConfig, SliceWorker};
use ghost_core::{
    error::{Error, Result},
    ids::JobId,
    runlog::Verdict,
};
use std::sync::Arc;

pub(super) async fn run(
    plan: &Plan,
    options: &RunOptions,
    worker: Arc<dyn SliceWorker>,
    journal: &Journal,
    state: &mut WorkflowState,
    admitted: &[usize],
    requalify: bool,
) -> Result<()> {
    check_ownership(plan, admitted)?;
    let attempts: Vec<_> = admitted.iter().map(|_| JobId::new()).collect();
    for (&index, &attempt) in admitted.iter().zip(&attempts) {
        state
            .nodes
            .insert(plan.nodes[index].id.clone(), NodeState::Running { attempt });
    }
    journal.save(state)?;
    journal.begin_effects(&attempts)?;
    let config = |index: usize| SliceRunnerConfig {
        repo: state.current_repo.clone(),
        spec_path: plan.nodes[index].spec.clone(),
        test_command: plan.nodes[index].test_command.clone(),
        runtime: options.runtime.clone(),
        branch_prefix: "ghost/workflow/".into(),
        runs_dir: journal.root.join("runs"),
    };
    let base = state.current_commit.clone();
    let first = build(
        &plan.nodes[admitted[0]],
        attempts[0],
        config(admitted[0]),
        worker.clone(),
        &base,
        plan.repair.as_ref(),
    );
    let outcomes = if admitted.len() == 2 {
        let second = build(
            &plan.nodes[admitted[1]],
            attempts[1],
            config(admitted[1]),
            worker,
            &base,
            plan.repair.as_ref(),
        );
        let (left, right) = tokio::join!(first, second);
        vec![left, right]
    } else {
        vec![first.await]
    };
    let uncertain = outcomes
        .iter()
        .any(|s| matches!(s, NodeState::Unknown { .. }));
    let mut failed = false;
    for ((&index, &attempt), mut next) in admitted.iter().zip(&attempts).zip(outcomes) {
        let node = &plan.nodes[index];
        if matches!(next, NodeState::Accepted { .. }) {
            if uncertain
                || state
                    .nodes
                    .values()
                    .any(|s| matches!(s, NodeState::Unknown { .. }))
            {
                next = NodeState::Failed {
                    attempt,
                    reason:
                        "qualified candidate retained but not integrated: sibling effects unknown"
                            .into(),
                };
            } else if requalify {
                match integrate::candidate(plan, state, node, &next, &journal.root).await {
                    Ok(integrated) => *state = integrated,
                    Err(e) => {
                        next = match e {
                            Error::Validation(_) | Error::Repository(_) => NodeState::Failed {
                                attempt,
                                reason: e.to_string(),
                            },
                            _ => NodeState::Unknown {
                                attempt,
                                reason: e.to_string(),
                            },
                        };
                    }
                }
            } else if let NodeState::Accepted { repo, commit, .. } = &next {
                state.current_repo = repo.clone();
                state.current_commit = commit.clone();
            }
        }
        if !matches!(next, NodeState::Accepted { .. }) || !requalify {
            state.nodes.insert(node.id.clone(), next);
        }
        failed |= !matches!(state.nodes[&node.id], NodeState::Accepted { .. });
        journal.save(state)?;
    }
    let unknown = state
        .nodes
        .values()
        .any(|s| matches!(s, NodeState::Unknown { .. }));
    if !unknown {
        journal.checkpoint(state)?;
    }
    if failed {
        return Err(Error::Execution(format!(
            "workflow wave did not qualify; downstream work blocked, state {}",
            journal.root.display()
        )));
    }
    Ok(())
}

async fn build(
    node: &Node,
    attempt: JobId,
    config: SliceRunnerConfig,
    worker: Arc<dyn SliceWorker>,
    base: &str,
    repair: Option<&crate::slice::repair::RepairPolicy>,
) -> NodeState {
    let repair = repair.map(|policy| crate::slice::repair::ScopedRepair {
        policy,
        owns: &node.owns,
    });
    match runner::run_with_policy(config, worker, Some(attempt), None, repair).await {
        Ok(outcome) if outcome.verdict == Verdict::Pass => {
            candidate::accepted(node, attempt, &outcome.run_log_path, base)
                .await
                .unwrap_or_else(|e| NodeState::Failed {
                    attempt,
                    reason: e.to_string(),
                })
        }
        Ok(outcome) => NodeState::Failed {
            attempt,
            reason: format!(
                "slice did not pass; evidence {}",
                outcome.run_log_path.display()
            ),
        },
        Err(e) => NodeState::Unknown {
            attempt,
            reason: e.to_string(),
        },
    }
}

fn check_ownership(plan: &Plan, admitted: &[usize]) -> Result<()> {
    for (position, &index) in admitted.iter().enumerate() {
        for &other in &admitted[position + 1..] {
            for left in &plan.nodes[index].owns {
                for right in &plan.nodes[other].owns {
                    let a = left.trim_end_matches('/').to_lowercase();
                    let b = right.trim_end_matches('/').to_lowercase();
                    if a == b || a.starts_with(&format!("{b}/")) || b.starts_with(&format!("{a}/"))
                    {
                        return Err(Error::Validation(format!("parallel ownership conflict: {} ({left}) and {} ({right}); resolve ownership or add a dependency", plan.nodes[index].id, plan.nodes[other].id)));
                    }
                }
            }
        }
    }
    Ok(())
}
