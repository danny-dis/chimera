//! Explicit opt-in configuration search. The proposer never owns evaluation.
use super::{require, CampaignProjection, Purpose};
use crate::contracts::{CandidateConfig, Digest};
use crate::identity::artifact_digest;

#[derive(Clone, Debug, PartialEq)]
pub enum ProposalOutcome {
    Candidate(CandidateConfig),
    Stop,
}

impl CampaignProjection {
    pub fn adaptive_report(&self) -> Option<serde_json::Value> {
        self.adaptive.as_ref().map(|policy| serde_json::json!({
            "proposal_attempts": self.attempts.values().filter(|a| a.purpose == Purpose::Proposal).count(),
            "admitted_candidates": self.admitted_candidates.len(),
            "policy": policy,
            "adapter_digest": self.adapter_digest,
            "proposal_search_stopped": self.proposal_outcomes.values().any(|o| matches!(o, ProposalOutcome::Stop)),
            "model_identity_and_inference_location": "operator_configured_unverified",
            "real_model_qualified": false,
            "model_server_work_completion": "unmeasured",
            "candidate_authority": "exact_response_bound_proposals_not_finite_grid",
            "automatic_adoption": false
        }))
    }
    pub(super) fn candidate_allowed(&self, plan: &StudyPlan, digest: &Digest) -> bool {
        let configs = if self.adaptive.is_some() {
            self.admitted_candidates.values().collect::<Vec<_>>()
        } else {
            plan.candidate_search_space
                .candidates
                .iter()
                .collect::<Vec<_>>()
        };
        configs
            .iter()
            .any(|c| serde_json::to_vec(c).is_ok_and(|b| artifact_digest(&b) == *digest))
    }
    pub(super) fn admit_config(
        &mut self,
        plan: &StudyPlan,
        proposal: &str,
        config: &CandidateConfig,
    ) -> Result<()> {
        config.validate()?;
        require(
            self.adaptive.is_some() && self.schedule.is_none(),
            "adaptive selection closed or not configured",
        )?;
        require(
            self.attempts
                .values()
                .all(|a| a.observed && !a.unknown_effect),
            "unresolved attempt blocks candidate admission",
        )?;
        require(
            self.attempts
                .get(proposal)
                .is_some_and(|a| a.purpose == Purpose::Proposal && a.successful),
            "candidate requires successful proposal evidence",
        )?;
        require(
            self.proposal_outcomes.get(proposal)
                == Some(&ProposalOutcome::Candidate(config.clone())),
            "candidate must equal the proposal response, not a success flag",
        )?;
        let digest = artifact_digest(&serde_json::to_vec(config)?);
        require(
            digest != plan.baseline_digest && !self.candidate_allowed(plan, &digest),
            "duplicate adaptive configuration",
        )?;
        require(
            !self.admitted_candidates.contains_key(proposal)
                && self.admitted_candidates.len() < plan.budgets.max_candidates as usize,
            "proposal already used or candidate budget exhausted",
        )?;
        self.admitted_candidates
            .insert(proposal.to_owned(), config.clone());
        Ok(())
    }
}
use crate::contracts::StudyPlan;
use crate::{ResearchError, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdaptivePolicy {
    pub schema_version: u32,
    pub endpoint: String,
    pub model: String,
    pub max_proposals: u32,
    pub max_proposal_time_ms: u64,
}
impl AdaptivePolicy {
    pub fn validate(&self, plan: &StudyPlan) -> Result<()> {
        let port = self
            .endpoint
            .strip_prefix("http://127.0.0.1:")
            .and_then(|v| v.strip_suffix("/v1/chat/completions"));
        let valid_port = port.is_some_and(|v| {
            !v.is_empty()
                && v.len() <= 5
                && v.bytes().all(|b| b.is_ascii_digit())
                && v.parse::<u16>().is_ok_and(|p| p > 0)
        });
        if self.schema_version != 1
            || !valid_port
            || self.model.trim().is_empty()
            || self.model.len() > 128
            || self.model.chars().any(char::is_control)
            || !(1..=16).contains(&self.max_proposals)
            || self.max_proposals > plan.budgets.max_candidates
            || !(1..=60_000).contains(&self.max_proposal_time_ms)
            || self.max_proposal_time_ms >= plan.budgets.max_wall_time_ms
        {
            return Err(ResearchError::Validation(
                "invalid bounded local adaptive policy".into(),
            ));
        }
        Ok(())
    }
}
