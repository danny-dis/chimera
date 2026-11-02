#[cfg(test)]
#[path = "completion_plan_tests.rs"]
mod completion_plan_tests;

use super::{completion_policy::PublicationPolicy, journal::NodeState};
use crate::slice::repair::RepairPolicy;
use ghost_core::{
    error::{Error, Result},
    workflow::{Workflow, WorkflowTask},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub depends_on: Vec<String>,
    pub spec: PathBuf,
    pub test_command: String,
    pub owns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u32,
    nodes: Vec<Node>,
    final_command: String,
    #[serde(default)]
    repair: Option<RepairPolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    publication: Option<PublicationPolicy>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub nodes: Vec<Node>,
    pub final_command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repair: Option<RepairPolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publication: Option<PublicationPolicy>,
    inputs: BTreeMap<PathBuf, Vec<u8>>,
    frozen_shape: serde_json::Value,
}

impl Plan {
    pub fn load(path: &Path) -> Result<Self> {
        let path = path.canonicalize()?;
        let mut manifest: Manifest = serde_json::from_slice(&bounded_read(&path)?)?;
        if manifest.schema_version != 1 || manifest.nodes.is_empty() || manifest.nodes.len() > 256 {
            return Err(Error::Validation(
                "workflow requires schema 1 and 1..=256 nodes".into(),
            ));
        }
        if manifest.final_command.trim().is_empty() {
            return Err(Error::Validation(
                "whole-artifact verification command is required".into(),
            ));
        }
        if let Some(policy) = &manifest.repair {
            policy.validate()?;
        }
        if let Some(policy) = &mut manifest.publication {
            policy.freeze(path.parent().unwrap())?;
        }
        let mut plan = Self {
            nodes: manifest.nodes,
            final_command: manifest.final_command,
            repair: manifest.repair,
            publication: manifest.publication,
            inputs: BTreeMap::new(),
            frozen_shape: serde_json::Value::Null,
        };
        plan.graph()
            .validate()
            .map_err(|e| Error::Validation(e.to_string()))?;
        for node in &mut plan.nodes {
            if node.test_command.trim().is_empty()
                || node.owns.is_empty()
                || node.owns.iter().any(|p| !valid_owner(p))
            {
                return Err(Error::Validation(format!(
                    "node {} requires verification and relative file ownership",
                    node.id
                )));
            }
            node.spec = path.parent().unwrap().join(&node.spec).canonicalize()?;
            for input in [
                node.spec.clone(),
                PathBuf::from(format!("{}.checks.json", node.spec.display())),
            ] {
                plan.inputs.insert(input.clone(), bounded_read(&input)?);
            }
        }
        let total: usize = plan.inputs.values().map(Vec::len).sum();
        if total > 4 * 1024 * 1024 {
            return Err(Error::Validation(
                "combined workflow inputs exceed 4 MiB".into(),
            ));
        }
        plan.frozen_shape = plan.shape();
        Ok(plan)
    }

    fn graph(&self) -> Workflow {
        self.nodes.iter().fold(Workflow::new("app"), |graph, node| {
            let mut task = WorkflowTask::new(&node.id, "slice");
            task.depends_on = node.depends_on.clone();
            graph.add_task(task)
        })
    }

    pub(crate) fn ensure_unchanged(&self) -> Result<()> {
        if self.frozen_shape != self.shape() {
            return Err(Error::Validation(
                "validated workflow plan was mutated".into(),
            ));
        }
        for (path, expected) in &self.inputs {
            if bounded_read(path)? != *expected {
                return Err(Error::Validation(format!(
                    "frozen workflow input changed: {}",
                    path.display()
                )));
            }
        }
        if let Some(policy) = &self.publication {
            policy.ensure_unchanged()?;
        }
        Ok(())
    }

    fn shape(&self) -> serde_json::Value {
        let mut shape =
            serde_json::json!({"nodes": self.nodes, "final_command": self.final_command});
        if let Some(policy) = &self.repair {
            shape["repair"] = serde_json::to_value(policy).expect("repair policy is serializable");
        }
        if let Some(policy) = &self.publication {
            shape["publication"] =
                serde_json::to_value(policy).expect("publication policy is serializable");
        }
        shape
    }

    pub(crate) fn validate_specs(&self, base: &str) -> Result<()> {
        self.ensure_unchanged()?;
        for node in &self.nodes {
            let spec = crate::slice::specparse::parse(&node.spec)?;
            let report = crate::slice::intake::validate(&spec);
            if report.blocked() {
                return Err(Error::Validation(report.summary()));
            }
            crate::slice::acceptance::AcceptanceGate::freeze(&node.spec, &spec, base)?;
        }
        Ok(())
    }
}

fn bounded_read(path: &Path) -> Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 2 * 1024 * 1024 {
        return Err(Error::Validation("workflow input exceeds 2 MiB".into()));
    }
    Ok(bytes)
}

fn valid_owner(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains(['\\', ':', '\0'])
        && path.trim_end_matches('/').split('/').all(|part| {
            !part.is_empty() && part != "." && part != ".." && !part.eq_ignore_ascii_case(".git")
        })
}

/// Only persisted criterion-accepted outcomes satisfy dependencies; absence is not success.
pub fn frontier(nodes: &[Node], states: &BTreeMap<String, NodeState>) -> Vec<usize> {
    nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            matches!(states.get(&node.id), Some(NodeState::Pending))
                && node
                    .depends_on
                    .iter()
                    .all(|dep| matches!(states.get(dep), Some(NodeState::Accepted { .. })))
        })
        .map(|(index, _)| index)
        .collect()
}
