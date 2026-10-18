use super::{checked_git, tree};
use crate::{
    slice::{acceptance::AcceptanceGate, specparse},
    workflow::{candidate, frontier, Node, NodeState, Plan, WorkflowState},
};
use ghost_core::{
    acceptance::CriterionEvidence,
    error::{Error, Result},
};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

pub(super) async fn validate(plan: &Plan, state: &WorkflowState) -> Result<()> {
    let parallel = !state.contract["execution"].is_null();
    let common = candidate::common(&state.origin_repo).await?;
    let nodes: Vec<&Node> = if parallel {
        plan.nodes.iter().collect()
    } else {
        serial_order(plan, state)?
    };
    let mut previous = state.base_commit.clone();
    let mut serial_tip = None;
    for node in nodes {
        let NodeState::Accepted {
            attempt,
            commit,
            repo,
            run_log,
        } = &state.nodes[&node.id]
        else {
            return Err(Error::Validation("review node is not accepted".into()));
        };
        if candidate::common(repo).await? != common {
            return Err(Error::Validation(format!(
                "accepted node {} belongs to another Git repository",
                node.id
            )));
        }
        let expected_tree = tree(repo, commit).await?;
        let log = read(run_log)?;
        let header: Value =
            serde_json::from_slice(log.split(|b| *b == b'\n').next().unwrap_or_default())?;
        let base = if parallel {
            if header["kind"] != "integration_requalification"
                || header["node"] != node.id
                || header["commit"] != *commit
                || header["tree"] != expected_tree
            {
                return Err(Error::Validation(format!(
                    "integration evidence is not bound to node {}",
                    node.id
                )));
            }
            commit.clone()
        } else {
            if header["kind"] != "run_created" || header["job_id"] != attempt.to_string() {
                return Err(Error::Validation(format!(
                    "source evidence is not bound to node {} attempt",
                    node.id
                )));
            }
            String::from_utf8(
                checked_git(
                    repo,
                    &[
                        "show",
                        "--no-patch",
                        "--format=%P",
                        "--no-notes",
                        "--no-show-signature",
                        commit,
                        "--",
                    ],
                )
                .await?,
            )
            .map_err(|_| Error::Validation("invalid node parent identity".into()))?
            .trim()
            .into()
        };
        if !parallel {
            if base != previous {
                return Err(Error::Validation(format!(
                    "serial node {} does not extend the preceding accepted checkpoint",
                    node.id
                )));
            }
            previous = commit.clone();
            serial_tip = Some((repo, commit));
        }
        let spec = specparse::parse(&node.spec)?;
        let gate = AcceptanceGate::freeze(&node.spec, &spec, &base)?;
        let report: Value =
            serde_json::from_slice(&read(&run_log.with_extension("acceptance.json"))?)?;
        let evidence: CriterionEvidence = serde_json::from_value(report["evidence"].clone())?;
        if report["status"] != "passed"
            || !gate.all_criteria_pass(&evidence, &expected_tree)
            || !checks_match(node, &report, &evidence)?
        {
            return Err(Error::Validation(format!(
                "accepted evidence does not establish approved node {}",
                node.id
            )));
        }
    }
    if !parallel
        && !matches!(serial_tip, Some((repo, commit))
            if repo == &state.current_repo && commit == &state.current_commit)
    {
        return Err(Error::Validation(
            "serial candidate is not the final accepted task checkpoint".into(),
        ));
    }
    Ok(())
}

/// Replay only the existing ready-node ordering; never execute or alter a workflow.
fn serial_order<'a>(plan: &'a Plan, state: &WorkflowState) -> Result<Vec<&'a Node>> {
    let mut pending: BTreeMap<_, _> = plan
        .nodes
        .iter()
        .map(|node| (node.id.clone(), NodeState::Pending))
        .collect();
    let mut ordered = Vec::with_capacity(plan.nodes.len());
    while ordered.len() < plan.nodes.len() {
        let index = frontier(&plan.nodes, &pending)
            .first()
            .copied()
            .ok_or_else(|| {
                Error::Validation("serial review has no dependency-ready node".into())
            })?;
        let node = &plan.nodes[index];
        pending.insert(node.id.clone(), state.nodes[&node.id].clone());
        ordered.push(node);
    }
    Ok(ordered)
}

fn checks_match(node: &Node, report: &Value, evidence: &CriterionEvidence) -> Result<bool> {
    let path = PathBuf::from(format!("{}.checks.json", node.spec.display()));
    let plan: Value = serde_json::from_slice(&read(&path)?)?;
    let Some(expected) = plan["checks"].as_array() else {
        return Ok(false);
    };
    let Some(actual) = report["checks"].as_array() else {
        return Ok(false);
    };
    Ok(expected.len() == actual.len()
        && expected.iter().all(|check| {
            let Some(id) = check["criterion_id"].as_str() else {
                return false;
            };
            let Some(result) = evidence.results().iter().find(|r| r.criterion_id() == id) else {
                return false;
            };
            let Some(receipt) = actual.iter().find(|r| r["criterion_id"] == id) else {
                return false;
            };
            check["evaluator_id"] == result.evaluator_id()
                && receipt["command"] == check["command"]
                && receipt["exit_code"] == 0
                && receipt["output_ref"]
                    .as_str()
                    .is_some_and(|output| result.evidence_refs().iter().any(|r| r == output))
        }))
}

fn read(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(8 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 8 * 1024 * 1024 {
        return Err(Error::Validation("review evidence exceeds 8 MiB".into()));
    }
    Ok(bytes)
}
