use std::collections::{HashMap, HashSet};

use super::{StudyEvent, StudyStatus};
use crate::contracts::{Digest, Phase, StudyPlan, TrialStatus};
use crate::identity::artifact_digest;
use crate::{ResearchError, Result};

struct Pending {
    attempt: String,
    candidate: String,
    digest: Digest,
    phase: Phase,
    launched: bool,
}

pub(super) struct Projection {
    campaign: crate::campaign::CampaignProjection,
    pub(super) status: StudyStatus,
    attempts: HashSet<String>,
    candidates: HashMap<String, (Digest, Phase)>,
    pending: Option<Pending>,
    completed_baseline: bool,
}

impl Projection {
    pub(super) fn new() -> Self {
        Self {
            campaign: crate::campaign::CampaignProjection::default(),
            status: StudyStatus::Created,
            attempts: HashSet::new(),
            candidates: HashMap::new(),
            pending: None,
            completed_baseline: false,
        }
    }

    pub(super) fn apply(&mut self, plan: &StudyPlan, event: &StudyEvent) -> Result<()> {
        require(
            !matches!(
                self.status,
                StudyStatus::Cancelled | StudyStatus::Deferred | StudyStatus::Completed
            ),
            "terminal study is immutable",
        )?;
        match event {
            StudyEvent::Cancel => self.status = StudyStatus::Cancelled,
            StudyEvent::Campaign {
                event:
                    event @ (crate::campaign::CampaignEvent::Configure { .. }
                    | crate::campaign::CampaignEvent::LegacyConfigure { .. }
                    | crate::campaign::CampaignEvent::ConfigureScheduled { .. }
                    | crate::campaign::CampaignEvent::ConfigureAdaptive { .. }),
            } => {
                require(
                    self.status == StudyStatus::Created,
                    "campaign configuration must precede execution",
                )?;
                self.campaign.apply(plan, event)?;
            }
            StudyEvent::Campaign {
                event: event @ crate::campaign::CampaignEvent::CancelRequested {},
            } => self.campaign.apply(plan, event)?,
            StudyEvent::Campaign {
                event: event @ crate::campaign::CampaignEvent::Conclude { .. },
            } if self.status == StudyStatus::Created && self.campaign.cancel_requested => {
                self.campaign.apply(plan, event)?;
            }
            StudyEvent::Begin => {
                require(
                    self.status == StudyStatus::Created && !self.campaign.cancel_requested,
                    "study already began or cancellation requested",
                )?;
                self.status = StudyStatus::Running;
            }
            _ => {
                require(self.status == StudyStatus::Running, "study has not begun")?;
                self.apply_running(plan, event)?;
            }
        }
        Ok(())
    }

    fn apply_running(&mut self, plan: &StudyPlan, event: &StudyEvent) -> Result<()> {
        match event {
            StudyEvent::Campaign { event } => {
                require(self.pending.is_none(), "legacy attempt blocks campaign")?;
                self.campaign.apply(plan, event)?;
                if matches!(event, crate::campaign::CampaignEvent::Conclude { .. })
                    && !self.campaign.cancel_requested
                {
                    self.status = StudyStatus::Completed;
                }
            }
            StudyEvent::Prepare {
                attempt_id,
                candidate_id,
                candidate_digest,
                phase,
            } => {
                self.prepare(plan, attempt_id, candidate_id, candidate_digest, *phase)?;
            }
            StudyEvent::Launched { attempt_id } => {
                let pending = self.match_pending(attempt_id)?;
                require(!pending.launched, "attempt already launched")?;
                pending.launched = true;
            }
            StudyEvent::Recorded { receipt }
            | StudyEvent::RecordedWithArtifacts { receipt, .. } => {
                receipt.validate_against(plan)?;
                let pending = self.match_pending(&receipt.trial_id)?;
                require(pending.launched, "receipt requires a launched attempt")?;
                require(
                    pending.candidate == receipt.candidate_id
                        && pending.digest == receipt.candidate_digest
                        && pending.phase == receipt.phase,
                    "receipt attempt identity mismatch",
                )?;
                self.completed_baseline |=
                    receipt.phase == Phase::Baseline && receipt.status == TrialStatus::Completed;
                self.pending = None;
            }
            StudyEvent::Interrupted { attempt_id } => {
                self.match_pending(attempt_id)?;
                self.pending = None;
            }
            StudyEvent::Finish => {
                require(
                    self.pending.is_none() && self.completed_baseline,
                    "finish requires a completed baseline and no pending attempt",
                )?;
                self.status = StudyStatus::Deferred;
            }
            StudyEvent::Begin | StudyEvent::Cancel => {
                unreachable!("handled before running reducer")
            }
        }
        Ok(())
    }

    fn prepare(
        &mut self,
        plan: &StudyPlan,
        attempt: &str,
        candidate: &str,
        digest: &Digest,
        phase: Phase,
    ) -> Result<()> {
        require(
            self.campaign.manifest.is_none(),
            "legacy attempts cannot bypass campaign accounting",
        )?;
        valid_id(attempt)?;
        valid_id(candidate)?;
        require(
            self.pending.is_none(),
            "unresolved attempt blocks another preparation",
        )?;
        require(
            !self.attempts.contains(attempt),
            "attempt identity already used",
        )?;
        require(
            self.attempts.len() < plan.budgets.max_trials as usize,
            "trial preparation limit exceeded",
        )?;
        match phase {
            Phase::Confirmation => return Err(ResearchError::ConfirmationUnsupported),
            Phase::Baseline => {
                require(*digest == plan.baseline_digest, "baseline digest mismatch")?
            }
            Phase::Selection => {
                require(
                    self.completed_baseline,
                    "selection requires a completed baseline",
                )?;
                // Schema-v1 candidate identity is canonical serde JSON, not arbitrary equivalent bytes.
                let admitted = plan.candidate_search_space.candidates.iter().any(|config| {
                    serde_json::to_vec(config).is_ok_and(|bytes| artifact_digest(&bytes) == *digest)
                });
                require(
                    admitted,
                    "selection candidate is outside the frozen search space",
                )?;
            }
        }
        if let Some((known_digest, known_phase)) = self.candidates.get(candidate) {
            require(
                known_digest == digest && *known_phase == phase,
                "candidate label changed identity",
            )?;
        } else {
            require(
                !self.candidates.values().any(|(d, _)| d == digest),
                "candidate digest already has another label",
            )?;
            if phase == Phase::Selection {
                let selected = self
                    .candidates
                    .values()
                    .filter(|(_, p)| *p == Phase::Selection)
                    .count();
                require(
                    selected < plan.budgets.max_candidates as usize,
                    "candidate limit exceeded",
                )?;
            }
            self.candidates
                .insert(candidate.to_owned(), (digest.clone(), phase));
        }
        self.attempts.insert(attempt.to_owned());
        self.pending = Some(Pending {
            attempt: attempt.to_owned(),
            candidate: candidate.to_owned(),
            digest: digest.clone(),
            phase,
            launched: false,
        });
        Ok(())
    }

    fn match_pending(&mut self, attempt: &str) -> Result<&mut Pending> {
        let pending = self
            .pending
            .as_mut()
            .ok_or_else(|| ResearchError::Validation("no pending attempt".into()))?;
        require(
            pending.attempt == attempt,
            "pending attempt identity mismatch",
        )?;
        Ok(pending)
    }
}

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(ResearchError::Validation(message.into()))
    }
}

fn valid_id(value: &str) -> Result<()> {
    require(
        !value.is_empty()
            && value.len() <= 64
            && value.as_bytes()[0].is_ascii_alphanumeric()
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "invalid attempt or candidate ID",
    )
}
