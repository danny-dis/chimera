use serde::{Deserialize, Serialize};

use super::{invalid, Result};
use crate::contracts::Digest;
use crate::identity::artifact_digest;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    FixtureConformance,
    DescriptiveCorpus,
    ConfirmatoryStudy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriorUse {
    Unknown,
    KnownUnused,
    KnownUsed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub creator: String,
    pub known_fixture: bool,
    pub human_exposed: bool,
    pub optimizer_exposed: bool,
    pub external_prior_use: PriorUse,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SplitIdentity {
    pub split_digest: Digest,
    pub source_digests: Vec<Digest>,
    pub task_families: Vec<String>,
    pub case_ids: Vec<String>,
}

/// Digests and provenance are supplied by the trusted bundle capture controller.
/// This registry cannot establish external non-exposure or inspect source bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdmissionManifest {
    pub schema_version: u32,
    pub benchmark_digest: Digest,
    pub bundle_digest: Digest,
    pub exploration: SplitIdentity,
    pub selection: SplitIdentity,
    pub confirmation: SplitIdentity,
    pub evidence_kind: EvidenceKind,
    pub provenance: Provenance,
}

impl AdmissionManifest {
    pub fn parse(bytes: &[u8], max_bytes: usize) -> Result<Self> {
        let value: Self =
            crate::parse_strict(bytes, max_bytes).map_err(|_| invalid("invalid admission JSON"))?;
        value.validate()?;
        Ok(value)
    }

    pub fn digest(&self) -> Result<Digest> {
        self.validate()?;
        canonical_digest(self)
    }

    pub fn scientific_evidence_eligible(&self) -> bool {
        self.evidence_kind == EvidenceKind::ConfirmatoryStudy
            && !self.provenance.known_fixture
            && !self.provenance.human_exposed
            && !self.provenance.optimizer_exposed
            && self.provenance.external_prior_use == PriorUse::KnownUnused
    }

    pub(super) fn splits(&self) -> [&SplitIdentity; 3] {
        [&self.exploration, &self.selection, &self.confirmation]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessPhase {
    Confirmation,
    Reconstruction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateRole {
    Baseline,
    Finalist,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduledAccess {
    pub attempt_id: String,
    pub phase: AccessPhase,
    pub role: CandidateRole,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenSession {
    pub schema_version: u32,
    pub admission_digest: Digest,
    pub study_id: String,
    pub campaign_id: String,
    pub baseline_digest: Digest,
    pub finalist_digest: Digest,
    pub evaluator_digest: Digest,
    pub policy_digest: Digest,
    pub schedule: Vec<ScheduledAccess>,
}

impl FrozenSession {
    pub fn parse(bytes: &[u8], max_bytes: usize) -> Result<Self> {
        let value: Self =
            crate::parse_strict(bytes, max_bytes).map_err(|_| invalid("invalid session JSON"))?;
        value.validate()?;
        Ok(value)
    }

    pub fn digest(&self) -> Result<Digest> {
        self.validate()?;
        canonical_digest(self)
    }

    pub(super) fn candidate(&self, role: CandidateRole) -> &Digest {
        match role {
            CandidateRole::Baseline => &self.baseline_digest,
            CandidateRole::Finalist => &self.finalist_digest,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttemptState {
    Pending,
    Started,
    Succeeded,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryEntry {
    pub manifest: AdmissionManifest,
    pub manifest_digest: Digest,
    pub session: Option<FrozenSession>,
    pub session_digest: Option<Digest>,
    pub consumed: bool,
    pub exposed: bool,
    pub human_exposed: bool,
    pub phase: Option<AccessPhase>,
    pub attempts: Vec<AttemptState>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryStatus {
    pub schema_version: u32,
    pub entries: Vec<RegistryEntry>,
}

impl Default for RegistryStatus {
    fn default() -> Self {
        Self {
            schema_version: 1,
            entries: Vec::new(),
        }
    }
}

/// Returned only after the access intent has been durably published. Not an OS
/// access-control capability: cooperative runner code must gate bundle reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessGrant {
    pub campaign_id: String,
    pub session_digest: Digest,
    pub manifest_digest: Digest,
    pub benchmark_digest: Digest,
    pub bundle_digest: Digest,
    pub split_digest: Digest,
    pub candidate_digest: Digest,
    pub phase: AccessPhase,
    pub scientific_evidence_eligible: bool,
}

pub(super) fn canonical_digest<T: Serialize>(value: &T) -> Result<Digest> {
    let bytes =
        serde_json::to_vec(value).map_err(|_| invalid("cannot encode registry identity"))?;
    Ok(artifact_digest(&bytes))
}
