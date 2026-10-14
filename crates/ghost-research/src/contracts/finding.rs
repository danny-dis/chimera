use serde::{Deserialize, Serialize};

use super::{
    validation::{id, ids, require, text, version},
    Digest, EvidenceKind,
};
use crate::error::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingDecision {
    Adopt,
    Reject,
    Defer,
}

validated_struct!(Finding {
    pub schema_version: u32,
    pub study_id: String,
    pub candidate_id: String,
    pub candidate_digest: Digest,
    pub evidence_kind: EvidenceKind,
    pub decision: FindingDecision,
    pub adoption_eligible: bool,
    pub claim_scope: String,
    pub rationale: String,
    pub trial_ids: Vec<String>,
});

impl Finding {
    pub fn validate(&self) -> Result<()> {
        version(self.schema_version)?;
        id(&self.study_id)?;
        id(&self.candidate_id)?;
        self.evidence_kind.validate()?;
        text(&self.claim_scope, "claim_scope")?;
        text(&self.rationale, "rationale")?;
        ids(&self.trial_ids, "finding trial IDs", false)?;
        require(
            !self.adoption_eligible
                || (self.evidence_kind == EvidenceKind::DescriptiveCorpus
                    && self.decision == FindingDecision::Adopt),
            "fixture, rejected, or deferred findings cannot be adoption eligible",
        )
    }
}
