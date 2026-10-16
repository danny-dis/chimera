use super::{candidate, frontier, journal::Journal, NodeState, Plan, WorkflowState};
use crate::slice::{
    runner::{self, SliceRunnerConfig, SliceWorker},
    shell,
};
use ghost_core::{
    error::{Error, Result},
    ids::JobId,
    runlog::Verdict,
    worker::RuntimeId,
};
use std::{path::PathBuf, sync::Arc};

pub struct RunOptions {
    pub repo: PathBuf,
    pub state_dir: PathBuf,
    pub runtime: RuntimeId,
}

/// Serial resource policy: one builder/integrator and one immutable accepted head.
/// Unknown effects require explicit operator reconciliation, never worker replay.
pub async fn execute(
    plan: &Plan,
    options: &RunOptions,
    worker: Arc<dyn SliceWorker>,
) -> Result<WorkflowState> {
    drive(plan, options, worker, false).await
}

/// Stop after one durable accepted node, so restart needs no effect replay.
pub async fn step(
    plan: &Plan,
    options: &RunOptions,
    worker: Arc<dyn SliceWorker>,
) -> Result<WorkflowState> {
    drive(plan, options, worker, true).await
}

async fn drive(
    plan: &Plan,
    options: &RunOptions,
    worker: Arc<dyn SliceWorker>,
    one_node: bool,
) -> Result<WorkflowState> {
    plan.ensure_unchanged()?;
    let repo = options.repo.canonicalize()?;
    let common = candidate::common(&repo).await?;
    let journal = Journal::open(&options.state_dir, &common)?;
    if journal.root.starts_with(&repo) {
        return Err(Error::Configuration(
            "workflow state must be outside the target repository".into(),
        ));
    }
    let contract = serde_json::to_value(plan)?;
    let mut state = match journal.load()? {
        Some(state) => {
            if state.schema_version != 1
                || state.contract != contract
                || state.origin_repo != repo
                || state.nodes.len() != plan.nodes.len()
                || plan.nodes.iter().any(|n| !state.nodes.contains_key(&n.id))
            {
                return Err(Error::Validation(
                    "workflow contract, origin or schema changed; refusing resume".into(),
                ));
            }
            state
        }
        None => {
            let base = candidate::git(&repo, &["rev-parse", "HEAD"]).await?;
            candidate::unchanged(&repo, &base).await?;
            plan.validate_specs(&base)?;
            let state = WorkflowState {
                schema_version: 1,
                contract,
                origin_repo: repo.clone(),
                base_commit: base.clone(),
                current_repo: repo,
                current_commit: base,
                nodes: plan
                    .nodes
                    .iter()
                    .map(|n| (n.id.clone(), NodeState::Pending))
                    .collect(),
                final_state: NodeState::Pending,
                accepted: false,
                aborted: None,
            };
            journal.save(&state)?;
            state
        }
    };
    let mut interrupted = false;
    for status in state
        .nodes
        .values_mut()
        .chain(std::iter::once(&mut state.final_state))
    {
        if let NodeState::Running { attempt } = status {
            *status = NodeState::Unknown {
                attempt: *attempt,
                reason: "controller interrupted; effects unknown, not replayed".into(),
            };
            interrupted = true;
        }
    }
    if interrupted {
        journal.save(&state)?;
    }
    if state.aborted.is_some()
        || state
            .nodes
            .values()
            .chain(std::iter::once(&state.final_state))
            .any(|s| matches!(s, NodeState::Unknown { .. } | NodeState::Failed { .. }))
    {
        return Err(Error::Execution("workflow blocked by failed, aborted or unknown effects; inspect retained state, no work replayed".into()));
    }
    plan.ensure_unchanged()?;
    candidate::validate_checkpoints(&state).await?;
    journal.checkpoint(&state)?;
    if state.accepted {
        if !matches!(state.final_state, NodeState::Accepted { .. })
            || state
                .nodes
                .values()
                .any(|s| !matches!(s, NodeState::Accepted { .. }))
        {
            return Err(Error::Validation(
                "inconsistent accepted workflow state".into(),
            ));
        }
        return Ok(state);
    }
    loop {
        let ready = frontier(&plan.nodes, &state.nodes);
        let Some(&index) = ready.first() else { break };
        plan.ensure_unchanged()?;
        candidate::validate_checkpoints(&state).await?;
        let node = &plan.nodes[index];
        let attempt = JobId::new();
        state
            .nodes
            .insert(node.id.clone(), NodeState::Running { attempt });
        journal.save(&state)?;
        journal.begin_effect(attempt)?;
        let outcome = runner::run_controlled(
            SliceRunnerConfig {
                repo: state.current_repo.clone(),
                spec_path: node.spec.clone(),
                test_command: node.test_command.clone(),
                runtime: options.runtime.clone(),
                branch_prefix: "ghost/workflow/".into(),
                runs_dir: journal.root.join("runs"),
            },
            worker.clone(),
            Some(attempt),
            None,
        )
        .await;
        let next = match outcome {
            Ok(outcome) if outcome.verdict == Verdict::Pass => {
                match candidate::accepted(
                    node,
                    attempt,
                    &outcome.run_log_path,
                    &state.current_commit,
                )
                .await
                {
                    Ok(status) => status,
                    Err(e) => NodeState::Failed {
                        attempt,
                        reason: e.to_string(),
                    },
                }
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
        };
        let success = matches!(next, NodeState::Accepted { .. });
        let unknown = matches!(next, NodeState::Unknown { .. });
        if let NodeState::Accepted { repo, commit, .. } = &next {
            state.current_repo = repo.clone();
            state.current_commit = commit.clone();
        }
        state.nodes.insert(node.id.clone(), next);
        journal.save(&state)?;
        if !unknown {
            journal.checkpoint(&state)?;
        }
        if !success {
            return Err(Error::Execution(format!(
                "workflow node {} did not qualify; downstream work blocked, state {}",
                node.id,
                journal.root.display()
            )));
        }
        if one_node {
            return Ok(state);
        }
    }
    if state
        .nodes
        .values()
        .any(|s| !matches!(s, NodeState::Accepted { .. }))
    {
        return Err(Error::Execution(
            "workflow has no dependency-ready work; incomplete outcomes cannot pass".into(),
        ));
    }
    plan.ensure_unchanged()?;
    candidate::validate_checkpoints(&state).await?;
    let attempt = JobId::new();
    state.final_state = NodeState::Running { attempt };
    journal.save(&state)?;
    journal.begin_effect(attempt)?;
    let outcome = shell::shell(&state.current_repo, &plan.final_command).await;
    let check = match outcome {
        Ok(out) => {
            std::fs::write(journal.root.join("final.stdout"), &out.stdout)?;
            std::fs::write(journal.root.join("final.stderr"), &out.stderr)?;
            if !out.status.success() {
                Err(Error::Execution(format!(
                    "whole-artifact acceptance failed: {}",
                    out.status
                )))
            } else {
                plan.ensure_unchanged()?;
                candidate::validate_checkpoints(&state).await
            }
        }
        Err(e) => {
            state.final_state = NodeState::Unknown {
                attempt,
                reason: e.to_string(),
            };
            journal.save(&state)?;
            return Err(e);
        }
    };
    state.accepted = check.is_ok();
    state.final_state = match &check {
        Ok(()) => NodeState::Accepted {
            attempt,
            commit: state.current_commit.clone(),
            repo: state.current_repo.clone(),
            run_log: journal.root.join("final.stdout"),
        },
        Err(e) => NodeState::Failed {
            attempt,
            reason: e.to_string(),
        },
    };
    journal.save(&state)?;
    journal.checkpoint(&state)?;
    check?;
    Ok(state)
}

/// Operator attests that uncertain children/effects have been inspected/contained.
/// Aborting never accepts output or retries an attempt; evidence is preserved.
pub async fn abort(
    repo: &std::path::Path,
    state_dir: &std::path::Path,
    reason: &str,
) -> Result<()> {
    if reason.trim().is_empty() {
        return Err(Error::Validation("reconciliation reason required".into()));
    }
    let repo = repo.canonicalize()?;
    let journal = Journal::open(state_dir, &candidate::common(&repo).await?)?;
    let mut state = journal
        .load()?
        .ok_or_else(|| Error::NotFound("workflow state missing".into()))?;
    if state.origin_repo != repo || state.accepted {
        return Err(Error::Validation(
            "cannot abort a different or accepted workflow".into(),
        ));
    }
    state.aborted = Some(reason.into());
    state.accepted = false;
    journal.save(&state)?;
    journal.checkpoint(&state)
}
