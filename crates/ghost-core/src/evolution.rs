//! Generic bounded capability-evolution primitives.
//!
//! This module combines the strongest reusable ideas from AutoResearch and
//! SkillOpt without coupling the factory to either project:
//!
//! * immutable evaluation/holdout boundaries;
//! * explicit objectives and resource budgets;
//! * reversible, versioned candidate artifacts;
//! * strict validation-gated acceptance;
//! * reusable experiment lineage for skills, workflows and agents.
//!
//! The executor, optimizer model and concrete evaluator remain ports at the
//! factory/engine layer. This core module only defines deterministic contracts.

use serde::{Deserialize, Serialize};

/// What kind of capability is being evolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityKind {
    Skill,
    Workflow,
    Agent,
}

/// Whether a lower or higher metric value is better.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectiveDirection {
    Minimize,
    Maximize,
}

/// The single primary metric used for validation-gated acceptance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Objective {
    pub metric: String,
    pub direction: ObjectiveDirection,
    /// Optional target; reaching the target does not bypass validation.
    pub target: Option<f64>,
}

impl Objective {
    pub fn minimize(metric: impl Into<String>) -> Self {
        Self {
            metric: metric.into(),
            direction: ObjectiveDirection::Minimize,
            target: None,
        }
    }

    pub fn maximize(metric: impl Into<String>) -> Self {
        Self {
            metric: metric.into(),
            direction: ObjectiveDirection::Maximize,
            target: None,
        }
    }

    /// Strict improvement is deliberate: equal or worse candidates are rejected.
    pub fn strictly_improves(&self, baseline: f64, candidate: f64) -> bool {
        match self.direction {
            ObjectiveDirection::Minimize => candidate < baseline,
            ObjectiveDirection::Maximize => candidate > baseline,
        }
    }
}

/// Hard limits for an autonomous evolution session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionBudget {
    pub max_iterations: u32,
    pub max_wall_time_seconds: u64,
    pub max_cost_units: f64,
}

impl Default for EvolutionBudget {
    fn default() -> Self {
        Self {
            max_iterations: 100,
            max_wall_time_seconds: 86_400,
            max_cost_units: 100.0,
        }
    }
}

/// A measured metric produced by an evaluator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub value: f64,
}

impl Metric {
    pub fn new(name: impl Into<String>, value: f64) -> Self {
        Self {
            name: name.into(),
            value,
        }
    }
}

/// Validation evidence returned by an independent evaluator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evaluation {
    pub primary: Metric,
    pub holdout_passed: bool,
    pub evidence_refs: Vec<String>,
    pub notes: Vec<String>,
}

impl Evaluation {
    pub fn new(primary: Metric, holdout_passed: bool) -> Self {
        Self {
            primary,
            holdout_passed,
            evidence_refs: Vec::new(),
            notes: Vec::new(),
        }
    }
}

/// A reversible candidate mutation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub capability_kind: CapabilityKind,
    pub capability_id: String,
    pub base_version: String,
    pub candidate_version: String,
    pub change_summary: String,
    /// The optimizer/proposer identity. It does not imply authority to merge.
    pub proposer: String,
}

/// Outcome of a validation-gated candidate decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvolutionDecision {
    Accepted,
    Rejected,
    Blocked,
}

/// An auditable experiment record. The storage layer may persist this in the
/// factory event/provenance system or an external research store.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentRecord {
    pub experiment_id: String,
    pub candidate: Candidate,
    pub baseline: Metric,
    pub evaluation: Evaluation,
    pub decision: EvolutionDecision,
    pub reason: String,
}

/// Decide whether a candidate may advance.
///
/// Governance is intentionally separate: this function only evaluates the
/// objective + holdout gate. Policy, security, privileged-capability and
/// deployment approvals must be checked by the surrounding factory.
pub fn decide_candidate(
    objective: &Objective,
    baseline: &Metric,
    evaluation: &Evaluation,
) -> Result<EvolutionDecision, String> {
    if baseline.name != objective.metric {
        return Err(format!(
            "baseline metric '{}' does not match objective '{}'",
            baseline.name, objective.metric
        ));
    }
    if evaluation.primary.name != objective.metric {
        return Err(format!(
            "evaluation metric '{}' does not match objective '{}'",
            evaluation.primary.name, objective.metric
        ));
    }

    if !evaluation.holdout_passed {
        return Ok(EvolutionDecision::Rejected);
    }

    if objective.strictly_improves(baseline.value, evaluation.primary.value) {
        Ok(EvolutionDecision::Accepted)
    } else {
        Ok(EvolutionDecision::Rejected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximize_requires_strict_improvement() {
        let objective = Objective::maximize("score");
        assert!(objective.strictly_improves(0.7, 0.8));
        assert!(!objective.strictly_improves(0.7, 0.7));
        assert!(!objective.strictly_improves(0.7, 0.6));
    }

    #[test]
    fn minimize_requires_strict_improvement() {
        let objective = Objective::minimize("latency");
        assert!(objective.strictly_improves(10.0, 9.0));
        assert!(!objective.strictly_improves(10.0, 10.0));
        assert!(!objective.strictly_improves(10.0, 11.0));
    }

    #[test]
    fn holdout_is_required_for_acceptance() {
        let objective = Objective::maximize("score");
        let baseline = Metric::new("score", 0.7);
        let evaluation = Evaluation::new(Metric::new("score", 0.9), false);
        assert_eq!(
            decide_candidate(&objective, &baseline, &evaluation).unwrap(),
            EvolutionDecision::Rejected
        );
    }

    #[test]
    fn improved_holdout_candidate_is_accepted() {
        let objective = Objective::maximize("score");
        let baseline = Metric::new("score", 0.7);
        let evaluation = Evaluation::new(Metric::new("score", 0.9), true);
        assert_eq!(
            decide_candidate(&objective, &baseline, &evaluation).unwrap(),
            EvolutionDecision::Accepted
        );
    }
}
