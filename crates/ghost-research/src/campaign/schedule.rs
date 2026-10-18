use super::{require, CampaignProjection, Purpose};
use crate::confirmation_registry::{AccessPhase, CandidateRole, FrozenSession};
use crate::contracts::{Digest, StudyPlan};
use crate::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinalSchedule {
    pub finalist_digest: Digest,
    pub confirmation_session: Option<FrozenSession>,
}
impl FinalSchedule {
    pub(super) fn validate(&self, plan: &StudyPlan, cx: &CampaignProjection) -> Result<()> {
        require(
            cx.schedule_required && cx.schedule.is_none(),
            "schedule must freeze once under versioned configuration",
        )?;
        require(
            !cx.attempts.is_empty()
                && cx
                    .attempts
                    .values()
                    .all(|a| a.observed && !a.unknown_effect),
            "settled selection required before freeze",
        )?;
        require(
            cx.attempts.values().any(|a| {
                a.successful
                    && a.candidate_digest == self.finalist_digest
                    && matches!(a.purpose, Purpose::Baseline | Purpose::Selection)
            }),
            "finalist must have successful frozen selection evidence",
        )?;
        let paired =
            cx.confirmation_dataset.is_some() && self.finalist_digest != plan.baseline_digest;
        require(
            paired == self.confirmation_session.is_some(),
            "confirmation session must match configured phase",
        )?;
        if let Some(s) = &self.confirmation_session {
            require(
                s.digest().is_ok()
                    && s.study_id == plan.study_id
                    && s.campaign_id == plan.study_id
                    && s.baseline_digest == plan.baseline_digest
                    && s.finalist_digest == self.finalist_digest
                    && s.evaluator_digest == plan.evaluator_digest
                    && s.policy_digest == plan.policy_digest,
                "frozen session identity mismatch",
            )?;
            let expected = [
                (
                    "confirmation-baseline",
                    AccessPhase::Confirmation,
                    CandidateRole::Baseline,
                ),
                (
                    "confirmation-finalist",
                    AccessPhase::Confirmation,
                    CandidateRole::Finalist,
                ),
                (
                    "reproduction",
                    AccessPhase::Reconstruction,
                    CandidateRole::Finalist,
                ),
            ];
            require(
                s.schedule.len() == expected.len()
                    && s.schedule
                        .iter()
                        .zip(expected)
                        .all(|(a, (id, phase, role))| {
                            a.attempt_id == id && a.phase == phase && a.role == role
                        }),
                "paired schedule roles/order differ",
            )?;
        }
        Ok(())
    }
    pub(super) fn admit(
        &self,
        plan: &StudyPlan,
        cx: &CampaignProjection,
        id: &str,
        purpose: Purpose,
        candidate: &Digest,
        dataset: &Digest,
    ) -> Result<()> {
        let completed = cx
            .attempts
            .values()
            .filter(|a| {
                !matches!(
                    a.purpose,
                    Purpose::Baseline | Purpose::Selection | Purpose::Proposal
                )
            })
            .count();
        let expected = if self.confirmation_session.is_some() {
            match completed {
                0 => Some((
                    "confirmation-baseline",
                    Purpose::ConfirmationBaseline,
                    &plan.baseline_digest,
                )),
                1 => Some((
                    "confirmation-finalist",
                    Purpose::ConfirmationFinalist,
                    &self.finalist_digest,
                )),
                2 => Some(("reproduction", Purpose::Reproduction, &self.finalist_digest)),
                _ => None,
            }
        } else if completed == 0 {
            Some(("reproduction", Purpose::Reproduction, &self.finalist_digest))
        } else {
            None
        };
        let expected_dataset = if self.confirmation_session.is_some() {
            cx.confirmation_dataset
                .as_ref()
                .expect("validated configured confirmation")
        } else {
            &plan.benchmark_digest
        };
        require(
            expected.is_some_and(|(name, role, digest)| {
                name == id && role == purpose && digest == candidate
            }) && dataset == expected_dataset,
            "reservation differs from next frozen phase/dataset",
        )?;
        require(
            cx.attempts
                .values()
                .filter(|a| {
                    !matches!(
                        a.purpose,
                        Purpose::Baseline | Purpose::Selection | Purpose::Proposal
                    )
                })
                .all(|a| a.observed && a.successful && !a.unknown_effect),
            "failed frozen phase cannot authorize later access",
        )
    }
}
