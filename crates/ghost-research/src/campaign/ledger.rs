use super::{require, CampaignEvent, Purpose};
use crate::contracts::{Digest, StudyPlan};
use crate::evidence::ArtifactRef;
use crate::Result;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Attempt {
    pub candidate_digest: Digest,
    pub purpose: Purpose,
    pub reserved_bytes: u64,
    pub launched: bool,
    pub observed: bool,
    pub successful: bool,
    pub unknown_effect: bool,
    pub artifacts: Vec<ArtifactRef>,
}
#[derive(Clone, Debug, Default)]
pub struct CampaignProjection {
    pub adaptive: Option<super::adaptive::AdaptivePolicy>,
    pub adapter_digest: Option<Digest>,
    pub admitted_candidates: BTreeMap<String, crate::contracts::CandidateConfig>,
    pub proposal_outcomes: BTreeMap<String, super::adaptive::ProposalOutcome>,
    pub schedule_required: bool,
    pub confirmation_dataset: Option<Digest>,
    pub schedule: Option<super::FinalSchedule>,
    pub manifest: Option<ArtifactRef>,
    pub cancel_requested: bool,
    pub started_ms: u64,
    pub last_ms: u64,
    pub evidence_limit: u64,
    pub report_capacity: u64,
    reserved: u64,
    pub attempts: BTreeMap<String, Attempt>,
    pub report: Option<ArtifactRef>,
}
impl CampaignProjection {
    pub fn reserved_bytes(&self) -> u64 {
        self.reserved
    }
    pub fn apply(&mut self, plan: &StudyPlan, event: &CampaignEvent) -> Result<()> {
        let mut next = self.clone();
        next.reduce(plan, event)?;
        *self = next;
        Ok(())
    }
    fn reduce(&mut self, plan: &StudyPlan, event: &CampaignEvent) -> Result<()> {
        require(self.report.is_none(), "campaign finding is immutable")?;
        require(
            !self.cancel_requested
                || matches!(
                    event,
                    CampaignEvent::Observed { .. } | CampaignEvent::Conclude { .. }
                ),
            "requested cancellation accepts only cleanup and final report",
        )?;
        match event {
            CampaignEvent::ProposalObserved {
                attempt_id,
                raw_response,
                now_ms,
                elapsed_ms,
                artifacts,
            } => {
                let attempt = self.attempts.get(attempt_id).ok_or_else(|| {
                    crate::ResearchError::Validation("missing proposal attempt".into())
                })?;
                require(
                    attempt.purpose == Purpose::Proposal
                        && !self.proposal_outcomes.contains_key(attempt_id),
                    "response requires one unresolved proposal",
                )?;
                let reference = ArtifactRef {
                    digest: crate::identity::artifact_digest(raw_response.as_bytes()),
                    byte_len: raw_response.len() as u64,
                };
                require(
                    artifacts.contains(&reference),
                    "proposal response must match retained raw evidence",
                )?;
                let proposal = crate::program::proposal_wire::decode(raw_response.as_bytes())
                    .map_err(|_| {
                        crate::ResearchError::Validation("invalid proposal response".into())
                    })?;
                let outcome = match proposal {
                    crate::program::proposal_wire::Proposal::Candidate { config, .. } => {
                        super::adaptive::ProposalOutcome::Candidate(config)
                    }
                    crate::program::proposal_wire::Proposal::Stop { .. } => {
                        super::adaptive::ProposalOutcome::Stop
                    }
                };
                self.proposal_outcomes.insert(attempt_id.clone(), outcome);
                self.reduce(
                    plan,
                    &CampaignEvent::Observed {
                        attempt_id: attempt_id.clone(),
                        successful: true,
                        unknown_effect: false,
                        now_ms: *now_ms,
                        elapsed_ms: *elapsed_ms,
                        artifacts: artifacts.clone(),
                    },
                )?;
            }
            CampaignEvent::AdmitCandidate {
                proposal_id,
                config,
            } => {
                self.admit_config(plan, proposal_id, config)?;
            }
            CampaignEvent::FreezeSchedule { schedule } => {
                schedule.validate(plan, self)?;
                self.schedule = Some(schedule.clone());
            }
            CampaignEvent::CancelRequested {} => {
                require(self.manifest.is_some(), "campaign not configured")?;
                self.cancel_requested = true;
            }
            CampaignEvent::Configure {
                manifest,
                started_ms,
                evidence_limit,
                bundle_bytes,
            }
            | CampaignEvent::ConfigureScheduled {
                manifest,
                started_ms,
                evidence_limit,
                bundle_bytes,
                ..
            }
            | CampaignEvent::ConfigureAdaptive {
                manifest,
                started_ms,
                evidence_limit,
                bundle_bytes,
                ..
            }
            | CampaignEvent::LegacyConfigure {
                manifest,
                started_ms,
                evidence_limit,
                bundle_bytes,
            } => {
                let report_capacity = if !matches!(event, CampaignEvent::LegacyConfigure { .. }) {
                    plan.budgets.max_output_bytes
                } else {
                    0
                };
                require(
                    self.manifest.is_none() && *started_ms > 0,
                    "campaign already configured or invalid clock",
                )?;
                let initial = bundle_bytes
                    .checked_add(
                        if matches!(
                            event,
                            CampaignEvent::ConfigureScheduled { .. }
                                | CampaignEvent::ConfigureAdaptive { .. }
                        ) {
                            super::disk::METADATA_CAPACITY
                        } else {
                            0
                        },
                    )
                    .ok_or_else(|| {
                        crate::ResearchError::Validation("initial disk reservation overflow".into())
                    })?;
                require(
                    initial
                        .checked_add(report_capacity)
                        .is_some_and(|n| n <= *evidence_limit)
                        && manifest.byte_len <= plan.budgets.max_output_bytes,
                    "bundle must leave final report capacity",
                )?;
                self.manifest = Some(manifest.clone());
                self.started_ms = *started_ms;
                self.last_ms = *started_ms;
                self.evidence_limit = *evidence_limit;
                self.report_capacity = report_capacity;
                self.reserved = initial;
                if let CampaignEvent::ConfigureAdaptive {
                    policy,
                    adapter_digest,
                    ..
                } = event
                {
                    policy.validate(plan)?;
                    self.adaptive = Some(policy.clone());
                    self.adapter_digest = Some(adapter_digest.clone());
                }
                if let CampaignEvent::ConfigureScheduled {
                    confirmation_dataset,
                    ..
                }
                | CampaignEvent::ConfigureAdaptive {
                    confirmation_dataset,
                    ..
                } = event
                {
                    self.schedule_required = true;
                    self.confirmation_dataset = confirmation_dataset.clone();
                }
            }
            CampaignEvent::Reserve {
                attempt_id,
                candidate_digest,
                purpose,
                now_ms,
                bytes,
            }
            | CampaignEvent::ReserveScheduled {
                attempt_id,
                candidate_digest,
                purpose,
                now_ms,
                bytes,
                ..
            } => {
                require(self.manifest.is_some(), "campaign not configured")?;
                if self.schedule_required {
                    require(
                        *bytes
                            >= if *purpose == Purpose::Proposal {
                                super::disk::PROPOSAL_CAPACITY
                            } else {
                                super::disk::TRIAL_CAPACITY
                            },
                        "trial reservation must cover all controlled materialization",
                    )?;
                    let CampaignEvent::ReserveScheduled { dataset_digest, .. } = event else {
                        return Err(crate::ResearchError::Validation(
                            "legacy reservation cannot bypass frozen schedule".into(),
                        ));
                    };
                    if matches!(
                        purpose,
                        Purpose::Baseline | Purpose::Selection | Purpose::Proposal
                    ) {
                        require(
                            self.schedule.is_none() && *dataset_digest == plan.benchmark_digest,
                            "selection closed or wrong dataset",
                        )?;
                    } else {
                        let schedule = self.schedule.as_ref().ok_or_else(|| {
                            crate::ResearchError::Validation(
                                "final schedule must be frozen before non-selection dispatch"
                                    .into(),
                            )
                        })?;
                        schedule.admit(
                            plan,
                            self,
                            attempt_id,
                            *purpose,
                            candidate_digest,
                            dataset_digest,
                        )?;
                    }
                } else {
                    require(
                        matches!(event, CampaignEvent::Reserve { .. }),
                        "scheduled reservation requires versioned configuration",
                    )?;
                }
                require(!self.cancel_requested, "campaign cancellation requested")?;
                require(
                    *now_ms >= self.last_ms
                        && now_ms.saturating_sub(self.started_ms) < plan.budgets.max_wall_time_ms,
                    "campaign clock regressed or deadline expired",
                )?;
                require(
                    !attempt_id.is_empty()
                        && attempt_id.len() <= 64
                        && attempt_id
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || c == b'-'),
                    "invalid attempt identity",
                )?;
                require(
                    !self.attempts.contains_key(attempt_id),
                    "attempt identity reused",
                )?;
                require(
                    self.attempts
                        .values()
                        .all(|a| a.observed && !a.unknown_effect),
                    "unresolved launch blocks dispatch",
                )?;
                let remaining =
                    u64::from(plan.budgets.max_trials).saturating_sub(self.attempts.len() as u64);
                let reserved_final = if matches!(purpose, Purpose::Selection | Purpose::Proposal) {
                    u64::from(plan.budgets.max_trials)
                        .saturating_sub(u64::from(plan.budgets.max_candidates) + 1)
                        .clamp(1, 3)
                } else {
                    0
                };
                let dispatch_limit = self.evidence_limit.saturating_sub(self.report_capacity);
                require(
                    remaining > reserved_final,
                    "trial budget reserves reconstruction",
                )?;
                if reserved_final > 0 {
                    require(
                        plan.budgets
                            .max_trial_time_ms
                            .checked_mul(reserved_final + 1)
                            .is_some_and(|required| {
                                required
                                    <= plan
                                        .budgets
                                        .max_wall_time_ms
                                        .saturating_sub(now_ms.saturating_sub(self.started_ms))
                            }),
                        "campaign time reserves final verification",
                    )?;
                    require(
                        (if *purpose == Purpose::Proposal {
                            super::disk::TRIAL_CAPACITY
                        } else {
                            *bytes
                        })
                        .checked_mul(reserved_final + 1)
                        .and_then(|n| self.reserved.checked_add(n))
                        .is_some_and(|n| n <= dispatch_limit),
                        "evidence capacity reserves final verification",
                    )?;
                }
                require(
                    *bytes > 0
                        && self
                            .reserved
                            .checked_add(*bytes)
                            .is_some_and(|n| n <= dispatch_limit),
                    "campaign evidence budget exhausted",
                )?;
                if *purpose == Purpose::Baseline {
                    require(
                        self.attempts.is_empty() && *candidate_digest == plan.baseline_digest,
                        "baseline must be first and frozen",
                    )?;
                } else {
                    require(
                        self.attempts
                            .values()
                            .any(|a| a.purpose == Purpose::Baseline && a.successful),
                        "completed baseline required",
                    )?;
                }
                if *purpose == Purpose::Selection {
                    require(
                        *candidate_digest != plan.baseline_digest,
                        "baseline is not a novel candidate",
                    )?;
                    let digests: BTreeSet<_> = self
                        .attempts
                        .values()
                        .filter(|a| a.purpose == Purpose::Selection)
                        .map(|a| a.candidate_digest.as_str())
                        .collect();
                    require(
                        !digests.contains(candidate_digest.as_str())
                            && digests.len() < plan.budgets.max_candidates as usize,
                        "duplicate or over-budget candidate",
                    )?;
                    require(
                        self.candidate_allowed(plan, candidate_digest),
                        "candidate outside frozen search space",
                    )?;
                }
                if *purpose == Purpose::Proposal {
                    require(
                        !self.proposal_outcomes.values().any(|outcome| {
                            matches!(outcome, super::adaptive::ProposalOutcome::Stop)
                        }),
                        "proposal search already stopped",
                    )?;
                    let policy = self.adaptive.as_ref().ok_or_else(|| {
                        crate::ResearchError::Validation(
                            "proposal requires adaptive configuration".into(),
                        )
                    })?;
                    require(
                        self.attempts
                            .values()
                            .filter(|a| a.purpose == Purpose::Proposal)
                            .count()
                            < policy.max_proposals as usize,
                        "proposal call budget exhausted",
                    )?;
                }
                self.last_ms = *now_ms;
                self.reserved += bytes;
                self.attempts.insert(
                    attempt_id.clone(),
                    Attempt {
                        candidate_digest: candidate_digest.clone(),
                        purpose: *purpose,
                        reserved_bytes: *bytes,
                        launched: false,
                        observed: false,
                        successful: false,
                        unknown_effect: false,
                        artifacts: vec![],
                    },
                );
            }
            CampaignEvent::LaunchIntent {
                attempt_id,
                nonce,
                now_ms,
            } => {
                require(!self.cancel_requested, "campaign cancellation requested")?;
                require(
                    *now_ms >= self.last_ms
                        && now_ms.saturating_sub(self.started_ms) < plan.budgets.max_wall_time_ms,
                    "launch crossed campaign deadline or clock regressed",
                )?;
                let a = self.attempts.get_mut(attempt_id).ok_or_else(|| {
                    crate::ResearchError::Validation("missing reservation".into())
                })?;
                require(
                    !a.launched && !a.observed && !nonce.is_empty(),
                    "duplicate launch or missing nonce",
                )?;
                a.launched = true;
                a.unknown_effect = true;
                self.last_ms = *now_ms;
            }
            CampaignEvent::Observed {
                attempt_id,
                successful,
                unknown_effect,
                now_ms,
                elapsed_ms,
                artifacts,
            } => {
                let proposal = self
                    .attempts
                    .get(attempt_id)
                    .is_some_and(|a| a.purpose == Purpose::Proposal);
                if proposal && *successful {
                    require(
                        self.proposal_outcomes.contains_key(attempt_id),
                        "proposal success requires an exact response-bound outcome",
                    )?;
                    require(
                        self.adaptive
                            .as_ref()
                            .is_some_and(|p| *elapsed_ms <= p.max_proposal_time_ms),
                        "proposal crossed its configured deadline",
                    )?;
                }
                let a = self
                    .attempts
                    .get_mut(attempt_id)
                    .ok_or_else(|| crate::ResearchError::Validation("missing attempt".into()))?;
                require(
                    !a.observed && (a.launched || (self.cancel_requested && !*successful)),
                    "observation requires one launch or cancellation cleanup",
                )?;
                require(
                    !self.cancel_requested || !*successful,
                    "cancelled success is inadmissible",
                )?;
                let bytes = artifacts
                    .iter()
                    .try_fold(0u64, |n, r| n.checked_add(r.byte_len));
                require(
                    !artifacts.is_empty()
                        && artifacts.len() <= 32
                        && bytes.is_some_and(|n| n <= a.reserved_bytes),
                    "receipt exceeds reservation",
                )?;
                require(
                    *now_ms >= self.last_ms
                        && (!*successful
                            || (!*unknown_effect
                                && *elapsed_ms <= plan.budgets.max_trial_time_ms
                                && now_ms.saturating_sub(self.started_ms)
                                    < plan.budgets.max_wall_time_ms)),
                    "late success is not admissible",
                )?;
                a.observed = true;
                a.successful = *successful;
                a.unknown_effect = *unknown_effect;
                a.artifacts = artifacts.clone();
                self.last_ms = *now_ms;
            }
            CampaignEvent::Interrupted { attempt_id } => {
                let a = self.attempts.get_mut(attempt_id).ok_or_else(|| {
                    crate::ResearchError::Validation("missing interrupted attempt".into())
                })?;
                require(!a.observed, "cannot rewrite observed attempt")?;
                a.unknown_effect = true;
            }
            CampaignEvent::Conclude { report } => {
                require(
                    self.manifest.is_some() && report.byte_len <= plan.budgets.max_output_bytes,
                    "unconfigured or oversized finding",
                )?;
                if self.report_capacity > 0 {
                    let total = self.reserved.checked_add(report.byte_len);
                    require(
                        total.is_some_and(|n| n <= self.evidence_limit),
                        "final report exceeds campaign evidence budget",
                    )?;
                    self.reserved = total.expect("validated evidence total");
                }
                self.report = Some(report.clone());
            }
        }
        Ok(())
    }
}
