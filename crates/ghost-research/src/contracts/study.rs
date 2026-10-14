use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{
    validation::{id, ids, require, text, version},
    CandidateSearchSpace, Digest, MetricSpec,
};
use crate::error::{ResearchError, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    FixtureConformance,
    DescriptiveCorpus,
    ConfirmatoryStudy,
}

impl EvidenceKind {
    pub fn validate(&self) -> Result<()> {
        if *self == Self::ConfirmatoryStudy {
            Err(ResearchError::ConfirmationUnsupported)
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    TrustedLocalConfig,
}

validated_struct!(BudgetLimits {
    pub max_trials: u32,
    pub max_candidates: u32,
    pub max_wall_time_ms: u64,
    pub max_trial_time_ms: u64,
    pub max_context_bytes: u64,
    pub max_output_bytes: u64,
});

impl BudgetLimits {
    pub fn validate(&self) -> Result<()> {
        require(
            self.max_trials > 0
                && self.max_candidates > 0
                && self.max_wall_time_ms > 0
                && self.max_trial_time_ms > 0
                && self.max_context_bytes > 0
                && self.max_output_bytes > 0,
            "all budget limits must be positive",
        )?;
        require(
            self.max_trial_time_ms <= self.max_wall_time_ms,
            "trial time limit cannot exceed study wall time limit",
        )?;
        require(
            u64::from(self.max_trials) > u64::from(self.max_candidates),
            "trial budget must accommodate every candidate plus the baseline",
        )
    }
}

validated_struct!(StudyPlan {
    pub schema_version: u32,
    pub study_id: String,
    pub question: String,
    pub claim_scope: String,
    pub evidence_kind: EvidenceKind,
    pub execution_mode: ExecutionMode,
    pub baseline_digest: Digest,
    pub benchmark_digest: Digest,
    pub evaluator_digest: Digest,
    pub policy_digest: Digest,
    pub expected_case_ids: Vec<String>,
    pub expected_cohort_ids: Vec<String>,
    pub metrics: Vec<MetricSpec>,
    pub budgets: BudgetLimits,
    pub candidate_search_space: CandidateSearchSpace,
});

impl StudyPlan {
    pub fn validate(&self) -> Result<()> {
        version(self.schema_version)?;
        id(&self.study_id)?;
        text(&self.question, "question")?;
        text(&self.claim_scope, "claim_scope")?;
        self.evidence_kind.validate()?;
        ids(&self.expected_case_ids, "expected case IDs", false)?;
        ids(&self.expected_cohort_ids, "expected cohort IDs", false)?;
        self.budgets.validate()?;
        self.candidate_search_space.validate()?;
        require(
            self.candidate_search_space.candidates.len() as u64
                <= u64::from(self.budgets.max_candidates),
            "candidate search space exceeds candidate budget",
        )?;
        require(
            !self.metrics.is_empty(),
            "metric specifications must not be empty",
        )?;
        let mut seen = HashSet::new();
        for metric in &self.metrics {
            metric.validate()?;
            require(seen.insert(&metric.name), "duplicate metric name")?;
            require(
                u64::from(metric.coverage.min_cases) <= self.expected_case_ids.len() as u64
                    && u64::from(metric.coverage.min_cohorts)
                        <= self.expected_cohort_ids.len() as u64,
                "metric coverage exceeds expected cases or cohorts",
            )?;
        }
        Ok(())
    }
}
