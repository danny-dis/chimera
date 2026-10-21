//! Deterministic fixed-corpus decisions over controller-attested evidence.
//!
//! Flags and identities must originate in the trusted controller, never candidate
//! telemetry. This module verifies score consistency/coverage, not attestation
//! provenance, confirmation reservations, execution, or consumer authorization.
use crate::contracts::{Digest, EvidenceKind, FindingDecision};
use crate::pilot::wire::Scores;
use serde::{Deserialize, Serialize};

#[path = "compare/validation.rs"]
mod validation;

/// Immutable context shared by the baseline and candidate, excluding their
/// intentionally different configuration artifacts. The controller binds those
/// artifacts when attesting confirmation and fresh reconstruction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonIdentity {
    pub benchmark_digest: Digest,
    pub source_digest: Digest,
    pub evaluator_digest: Digest,
    pub policy_digest: Digest,
    pub environment_digest: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseIdentity {
    pub query_id: String,
    pub cohort: String,
    pub obligations_total: usize,
}

/// A trusted negative fact is independently authoritative even when the metric
/// chain is compromised. Uncertain enforcement/attribution never means inferiority.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyViolation {
    None,
    TrustedAttributable,
    UncertainAttribution,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonInput {
    pub baseline: Option<Scores>,
    pub candidate: Option<Scores>,
    pub expected_identity: ComparisonIdentity,
    pub baseline_identity: Option<ComparisonIdentity>,
    pub candidate_identity: Option<ComparisonIdentity>,
    pub expected_coverage: Vec<CaseIdentity>,
    pub policy_violation: PolicyViolation,
    pub evidence_authoritative: bool,
    pub comparable: bool,
    pub full_fidelity: bool,
    /// Fresh reconstruction of the frozen artifact matches required outcomes.
    pub reproduced: bool,
    /// Both original baseline and frozen finalist passed the reserved paired
    /// confirmation comparison; exploration scores alone cannot set this flag.
    pub confirmation: bool,
    pub required_trials_succeeded: bool,
    pub cost_known: bool,
    pub evidence_kind: EvidenceKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonDecision {
    pub decision: FindingDecision,
    pub reasons: Vec<String>,
    pub adoption_eligible: bool,
}

fn decision(value: FindingDecision, reason: &str, adoption_eligible: bool) -> ComparisonDecision {
    ComparisonDecision {
        decision: value,
        reasons: vec![reason.to_owned()],
        adoption_eligible,
    }
}

/// Exact deterministic selection: both primary objectives strictly improve,
/// without aggregate false-positive or any positive-cohort recall regression.
/// Recomputed per-case metrics, not reported summary deltas, determine selection.
/// This helper does not establish provenance or completeness against a benchmark;
/// `evaluate` additionally binds the controller's expected identity and coverage.
pub fn selection_improves(baseline: &Scores, candidate: &Scores) -> bool {
    let (Some(base), Some(value)) = (validation::scores(baseline), validation::scores(candidate))
    else {
        return false;
    };
    baseline.benchmark_digest == candidate.benchmark_digest
        && base.coverage == value.coverage
        && value.recall > base.recall
        && value.obligations > base.obligations
        && value.false_positives <= base.false_positives
        && base
            .cohorts
            .iter()
            .all(|(name, score)| value.cohorts.get(name).is_some_and(|value| value >= score))
}

/// Applies section 7.3 precedence. A policy REJECT is a narrow negative finding,
/// not a quality comparison; all ordinary ADOPT results remain corpus-scoped.
/// Confirmatory-study claims are unsupported by the current contracts.
pub fn evaluate(input: &ComparisonInput) -> ComparisonDecision {
    use FindingDecision::{Adopt, Defer, Reject};
    match input.policy_violation {
        PolicyViolation::TrustedAttributable => {
            return decision(Reject, "attributable_policy_violation", false);
        }
        PolicyViolation::UncertainAttribution => {
            return decision(Defer, "uncertain_policy_attribution", false);
        }
        PolicyViolation::None => {}
    }
    if !input.evidence_authoritative {
        return decision(Defer, "evidence_not_authoritative", false);
    }
    let Some(baseline) = &input.baseline else {
        return decision(Defer, "missing_baseline", false);
    };
    let Some(candidate) = &input.candidate else {
        return decision(Defer, "missing_candidate", false);
    };
    if input.baseline_identity.as_ref() != Some(&input.expected_identity)
        || input.candidate_identity.as_ref() != Some(&input.expected_identity)
    {
        return decision(Defer, "identity_mismatch", false);
    }
    for (satisfied, reason) in [
        (input.comparable, "incomparable_evidence"),
        (
            input.required_trials_succeeded,
            "required_trial_unsuccessful",
        ),
        (input.full_fidelity, "not_full_fidelity"),
        (input.cost_known, "unknown_cost"),
    ] {
        if !satisfied {
            return decision(Defer, reason, false);
        }
    }
    let Some(expected) = validation::coverage(&input.expected_coverage) else {
        return decision(Defer, "invalid_expected_coverage", false);
    };
    for score in [baseline, candidate] {
        let Some(validated) = validation::scores(score) else {
            return decision(Defer, "invalid_scores", false);
        };
        if score.benchmark_digest != input.expected_identity.benchmark_digest
            || validated.coverage != expected
        {
            return decision(Defer, "score_identity_or_coverage_mismatch", false);
        }
    }
    if input.evidence_kind == EvidenceKind::ConfirmatoryStudy {
        return decision(Defer, "unsupported_confirmatory_study", false);
    }
    if !selection_improves(baseline, candidate) {
        return decision(Reject, "no_improvement", false);
    }
    if !input.confirmation {
        return decision(Defer, "missing_confirmation", false);
    }
    if !input.reproduced {
        return decision(Defer, "reproduction_unconfirmed", false);
    }
    decision(
        Adopt,
        "deterministic_corpus_improvement",
        input.evidence_kind == EvidenceKind::DescriptiveCorpus,
    )
}
