use super::{batch, candidate, frontier, journal::Journal, NodeState, Plan, WorkflowState};
use crate::slice::{runner::SliceWorker, shell};
use ghost_core::{
    error::{Error, Result},
    ids::JobId,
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
    drive(plan, options, worker, false, 1).await
}

/// Stop after one durable accepted node, so restart needs no effect replay.
pub async fn step(
    plan: &Plan,
    options: &RunOptions,
    worker: Arc<dyn SliceWorker>,
) -> Result<WorkflowState> {
    drive(plan, options, worker, true, 1).await
}

/// Run at most two isolated builders, with serial exact-tree integration.
pub async fn execute_with_limit(
    plan: &Plan,
    options: &RunOptions,
    worker: Arc<dyn SliceWorker>,
    max_workers: usize,
) -> Result<WorkflowState> {
    drive(plan, options, worker, false, max_workers).await
}

/// Checkpoint after one dependency-ready wave (at most max_workers nodes).
pub async fn step_with_limit(
    plan: &Plan,
    options: &RunOptions,
    worker: Arc<dyn SliceWorker>,
    max_workers: usize,
) -> Result<WorkflowState> {
    drive(plan, options, worker, true, max_workers).await
}

async fn drive(
    plan: &Plan,
    options: &RunOptions,
    worker: Arc<dyn SliceWorker>,
    one_node: bool,
    max_workers: usize,
) -> Result<WorkflowState> {
    if !(1..=2).contains(&max_workers) {
        return Err(Error::Configuration("max_workers must be 1 or 2".into()));
    }
    plan.ensure_unchanged()?;
    let repo = options.repo.canonicalize()?;
    let common = candidate::common(&repo).await?;
    let journal = Journal::open(&options.state_dir, &common)?;
    if journal.root.starts_with(&repo) {
        return Err(Error::Configuration(
            "workflow state must be outside the target repository".into(),
        ));
    }
    let mut contract = serde_json::to_value(plan)?;
    if max_workers > 1 {
        contract["execution"] =
            serde_json::json!({"max_workers": max_workers, "integration_checks": 1});
    }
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
    if plan.publication.is_some() && matches!(state.final_state, NodeState::Accepted { .. }) {
        super::publication_controller::complete(plan, &journal, &mut state).await?;
        return Ok(state);
    }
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
        if ready.is_empty() {
            break;
        }
        plan.ensure_unchanged()?;
        candidate::validate_checkpoints(&state).await?;
        let admitted = &ready[..ready.len().min(max_workers)];
        batch::run(
            plan,
            options,
            worker.clone(),
            &journal,
            &mut state,
            admitted,
            max_workers > 1,
        )
        .await?;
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
    state.accepted = check.is_ok() && plan.publication.is_none();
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
    if check.is_ok() && plan.publication.is_some() {
        super::publication_controller::complete(plan, &journal, &mut state).await?;
    } else {
        journal.checkpoint(&state)?;
    }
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
