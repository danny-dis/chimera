use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{
    validation::{id, require, version},
    Coverage, Digest, Measurement, MetricObservation, StudyPlan,
};
use crate::error::{ResearchError, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Baseline,
    Selection,
    Confirmation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrialStatus {
    Completed,
    Failed,
    TimedOut,
    BudgetExceeded,
    Cancelled,
}

validated_struct!(TrialReceipt {
    pub schema_version: u32,
    pub study_id: String,
    pub trial_id: String,
    pub candidate_id: String,
    pub candidate_digest: Digest,
    pub phase: Phase,
    pub status: TrialStatus,
    pub benchmark_digest: Digest,
    pub evaluator_digest: Digest,
    pub policy_digest: Digest,
    pub coverage: Coverage,
    pub metrics: Vec<MetricObservation>,
});

impl TrialReceipt {
    pub fn validate(&self) -> Result<()> {
        version(self.schema_version)?;
        id(&self.study_id)?;
        id(&self.trial_id)?;
        id(&self.candidate_id)?;
        if self.phase == Phase::Confirmation {
            return Err(ResearchError::ConfirmationUnsupported);
        }
        self.coverage.validate()?;
        require(
            !self.metrics.is_empty(),
            "trial measurements must not be empty",
        )?;
        let mut seen = HashSet::new();
        for metric in &self.metrics {
            metric.validate()?;
            require(seen.insert(&metric.name), "duplicate trial metric name")?;
            require(
                self.status == TrialStatus::Completed
                    || matches!(&metric.measurement, Measurement::Unknown { .. }),
                "unsuccessful trials must not report known measurements",
            )?;
        }
        Ok(())
    }

    pub fn validate_against(&self, plan: &StudyPlan) -> Result<()> {
        self.validate()?;
        plan.validate()?;
        require(
            self.study_id == plan.study_id,
            "receipt belongs to a different study",
        )?;
        require(
            self.benchmark_digest == plan.benchmark_digest
                && self.evaluator_digest == plan.evaluator_digest
                && self.policy_digest == plan.policy_digest,
            "receipt provenance does not match study plan",
        )?;
        if self.phase == Phase::Baseline {
            require(
                self.candidate_digest == plan.baseline_digest,
                "baseline candidate digest mismatch",
            )?;
        }
        let cases: HashSet<_> = plan.expected_case_ids.iter().collect();
        let cohorts: HashSet<_> = plan.expected_cohort_ids.iter().collect();
        require(
            self.coverage.case_ids.iter().all(|id| cases.contains(id))
                && self
                    .coverage
                    .cohort_ids
                    .iter()
                    .all(|id| cohorts.contains(id)),
            "receipt coverage includes unexpected case or cohort IDs",
        )?;
        require(
            self.metrics.len() == plan.metrics.len(),
            "receipt metric set does not match plan",
        )?;
        for metric in &self.metrics {
            let spec = plan
                .metrics
                .iter()
                .find(|spec| spec.name == metric.name)
                .ok_or_else(|| {
                    ResearchError::Validation(format!("unexpected metric {}", metric.name))
                })?;
            metric.measurement.validate(spec)?;
            if matches!(&metric.measurement, Measurement::Known { .. }) {
                require(
                    self.coverage.case_ids.len() as u64 >= u64::from(spec.coverage.min_cases)
                        && self.coverage.cohort_ids.len() as u64
                            >= u64::from(spec.coverage.min_cohorts),
                    "known metric has insufficient coverage",
                )?;
            }
        }
        if self.status == TrialStatus::Completed {
            require(
                self.coverage.case_ids.len() == cases.len()
                    && self.coverage.cohort_ids.len() == cohorts.len(),
                "completed trial is missing expected cases or cohorts",
            )?;
        }
        Ok(())
    }
}
