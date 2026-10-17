use super::{NodeState, WorkflowState};
use ghost_core::{
    acceptance::{AcceptanceContract, CriterionEvidence},
    error::{Error, Result},
};
use serde::Deserialize;
use std::{collections::BTreeSet, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IntegrationProof {
    kind: String,
    node: String,
    prior_checkpoint: NodeState,
    qualified_source: NodeState,
    parent: String,
    commit: String,
    tree: String,
}

pub(super) fn evidence(log: &Path, tree: &str) -> Result<()> {
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(log.with_extension("acceptance.json"))?)?;
    if report["status"] != "passed" || report["evidence"]["candidate_tree"] != tree {
        return Err(Error::Validation(
            "accepted checkpoint evidence changed".into(),
        ));
    }
    let contract: AcceptanceContract =
        serde_json::from_slice(&std::fs::read(log.with_extension("contract.json"))?)?;
    let evidence: CriterionEvidence = serde_json::from_value(report["evidence"].clone())?;
    contract
        .validate_evidence(&evidence, tree)
        .map_err(|e| Error::Validation(e.to_string()))?;
    if evidence
        .results()
        .iter()
        .flat_map(|r| r.evidence_refs())
        .any(|path| !Path::new(path).is_file())
    {
        return Err(Error::Validation(
            "accepted checkpoint criterion output disappeared".into(),
        ));
    }
    Ok(())
}

/// Validate the retained proof DAG, not just the latest combined-tree receipt.
/// Historical output presence/contract validation is not proof of immutable bytes.
pub(super) fn history(state: &WorkflowState) -> Result<()> {
    let mut pending: Vec<_> = state.nodes.values().cloned().collect();
    let mut visited = BTreeSet::new();
    while let Some(status) = pending.pop() {
        let NodeState::Accepted {
            commit, run_log, ..
        } = status
        else {
            continue;
        };
        if !visited.insert(run_log.clone()) {
            continue;
        }
        if visited.len() > 65536 {
            return Err(Error::Validation(
                "integration proof history exceeds supported bound".into(),
            ));
        }
        let bytes = std::fs::read(&run_log)?;
        if bytes.len() > 8 * 1024 * 1024 {
            return Err(Error::Validation(
                "integration provenance log exceeds 8 MiB".into(),
            ));
        }
        let first: serde_json::Value =
            serde_json::from_slice(bytes.split(|b| *b == b'\n').next().unwrap_or_default())?;
        let tree = if first["kind"] == "integration_requalification" {
            let proof: IntegrationProof = serde_json::from_value(first)?;
            if proof.kind != "integration_requalification"
                || proof.node.trim().is_empty()
                || proof.commit != commit
                || proof.parent == commit
                || !matches!(proof.qualified_source, NodeState::Accepted { .. })
                || !run_log.with_extension("regression.txt").is_file()
            {
                return Err(Error::Validation(
                    "integration provenance or regression output changed".into(),
                ));
            }
            for ancestor in [proof.prior_checkpoint, proof.qualified_source] {
                if matches!(&ancestor, NodeState::Accepted { run_log: prior, .. } if prior == &run_log)
                {
                    return Err(Error::Validation(
                        "self-referencing integration proof".into(),
                    ));
                }
                pending.push(ancestor);
            }
            proof.tree
        } else if first["kind"] == "run_created" {
            if !state.contract["repair"].is_null() {
                crate::slice::repair::validate_archive(&run_log, &state.contract["repair"])?;
            }
            let report: serde_json::Value =
                serde_json::from_slice(&std::fs::read(run_log.with_extension("acceptance.json"))?)?;
            report["evidence"]["candidate_tree"]
                .as_str()
                .ok_or_else(|| Error::Validation("source proof has no tree".into()))?
                .into()
        } else {
            return Err(Error::Validation(
                "unrecognized integration/source provenance".into(),
            ));
        };
        evidence(&run_log, &tree)?;
    }
    Ok(())
}
