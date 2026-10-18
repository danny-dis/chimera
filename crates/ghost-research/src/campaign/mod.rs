pub mod adaptive;
pub mod disk;
mod ledger;
mod schedule;
use crate::contracts::{Digest, StudyPlan};
use crate::evidence::ArtifactRef;
use crate::state::{StudyEvent, StudySnapshot};
use crate::{ResearchError, Result};
pub use ledger::{Attempt, CampaignProjection};
pub use schedule::FinalSchedule;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    Baseline,
    Proposal,
    Selection,
    ConfirmationBaseline,
    ConfirmationFinalist,
    Reproduction,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CampaignEvent {
    /// Replay derives the authorized outcome from exact retained response bytes.
    ProposalObserved {
        attempt_id: String,
        raw_response: String,
        now_ms: u64,
        elapsed_ms: u64,
        artifacts: Vec<ArtifactRef>,
    },
    AdmitCandidate {
        proposal_id: String,
        config: crate::contracts::CandidateConfig,
    },
    CancelRequested {},
    #[serde(rename = "configure")]
    LegacyConfigure {
        manifest: ArtifactRef,
        started_ms: u64,
        evidence_limit: u64,
        bundle_bytes: u64,
    },
    #[serde(rename = "configure_budgeted")]
    Configure {
        manifest: ArtifactRef,
        started_ms: u64,
        evidence_limit: u64,
        bundle_bytes: u64,
    },
    ConfigureScheduled {
        manifest: ArtifactRef,
        started_ms: u64,
        evidence_limit: u64,
        bundle_bytes: u64,
        confirmation_dataset: Option<Digest>,
    },
    ConfigureAdaptive {
        manifest: ArtifactRef,
        started_ms: u64,
        evidence_limit: u64,
        bundle_bytes: u64,
        confirmation_dataset: Option<Digest>,
        policy: adaptive::AdaptivePolicy,
        adapter_digest: Digest,
    },
    FreezeSchedule {
        schedule: FinalSchedule,
    },
    ReserveScheduled {
        attempt_id: String,
        candidate_digest: Digest,
        purpose: Purpose,
        now_ms: u64,
        bytes: u64,
        dataset_digest: Digest,
    },
    Reserve {
        attempt_id: String,
        candidate_digest: Digest,
        purpose: Purpose,
        now_ms: u64,
        bytes: u64,
    },
    LaunchIntent {
        attempt_id: String,
        nonce: String,
        now_ms: u64,
    },
    Observed {
        attempt_id: String,
        successful: bool,
        unknown_effect: bool,
        now_ms: u64,
        elapsed_ms: u64,
        artifacts: Vec<ArtifactRef>,
    },
    Interrupted {
        attempt_id: String,
    },
    Conclude {
        report: ArtifactRef,
    },
}
impl CampaignEvent {
    pub fn artifacts(&self) -> Vec<&ArtifactRef> {
        match self {
            Self::Configure { manifest, .. }
            | Self::LegacyConfigure { manifest, .. }
            | Self::ConfigureScheduled { manifest, .. }
            | Self::ConfigureAdaptive { manifest, .. } => {
                vec![manifest]
            }
            Self::Observed { artifacts, .. } | Self::ProposalObserved { artifacts, .. } => {
                artifacts.iter().collect()
            }
            Self::Conclude { report } => vec![report],
            _ => vec![],
        }
    }
}
pub fn project(snapshot: &StudySnapshot) -> Result<CampaignProjection> {
    let mut result = CampaignProjection::default();
    for event in snapshot.events() {
        if let StudyEvent::Campaign { event } = event {
            result.apply(snapshot.plan(), event)?;
        }
    }
    Ok(result)
}
pub(crate) fn require(value: bool, reason: &str) -> Result<()> {
    if value {
        Ok(())
    } else {
        Err(ResearchError::Validation(reason.into()))
    }
}
pub fn reservation_bytes(plan: &StudyPlan) -> Result<u64> {
    plan.budgets
        .max_output_bytes
        .checked_mul(32)
        .and_then(|n| n.checked_add(65536))
        .ok_or_else(|| ResearchError::Validation("evidence reservation overflow".into()))
}
