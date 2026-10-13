//! Opt-in versioned criterion/evidence contract. Legacy NLSpec remains unchanged.
//! References are claims, not proof of evaluator execution, authenticity or isolation.
//! The consuming engine must bind them to its own protected evaluator receipts.

use crate::NLSpec;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashSet;
use thiserror::Error;

pub const CONTRACT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AcceptanceError {
    #[error("{field} must not be blank")]
    BlankField { field: &'static str },
    #[error("{field} must be a literal 40-character lowercase Git object id")]
    InvalidObjectId { field: &'static str },
    #[error("unsupported schema version {version}")]
    UnsupportedVersion { version: u32 },
    #[error("criterion evidence is incomplete or contains extra results")]
    IncompleteResults,
    #[error("criterion mapping does not match the original specification")]
    CriterionMappingMismatch,
    #[error("evidence does not match the original requirement, base or policy")]
    ContractMismatch,
    #[error("duplicate or unknown criterion `{criterion_id}`")]
    InvalidCriterion { criterion_id: String },
    #[error("candidate tree does not match the expected candidate")]
    CandidateTreeMismatch,
    #[error("criterion `{criterion_id}` lacks an evaluator or nonblank reference claims")]
    MissingAssessment { criterion_id: String },
    #[error("criterion `{criterion_id}` is not passed")]
    CriterionNotPassed { criterion_id: String },
}

fn version(value: u32) -> Result<(), AcceptanceError> {
    if value != CONTRACT_VERSION {
        return Err(AcceptanceError::UnsupportedVersion { version: value });
    }
    Ok(())
}
fn object_id(value: &str, field: &'static str) -> Result<(), AcceptanceError> {
    if value.len() != 40
        || !value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(AcceptanceError::InvalidObjectId { field });
    }
    Ok(())
}
fn nonblank(value: &str, field: &'static str) -> Result<(), AcceptanceError> {
    if value.trim().is_empty() {
        return Err(AcceptanceError::BlankField { field });
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FrozenCriterion {
    id: String,
    text: String,
}

/// Private fields and no mutators; equality is checked against the controller's
/// original snapshot, never solely against a worker-supplied contract.
#[derive(Debug, Clone, Serialize)]
pub struct AcceptanceContract {
    schema_version: u32,
    spec: NLSpec,
    base_commit: String,
    policy_id: String,
    criteria: Vec<FrozenCriterion>,
}

impl AcceptanceContract {
    pub fn new(spec: &NLSpec, base_commit: &str, policy_id: &str) -> Result<Self, AcceptanceError> {
        nonblank(&spec.description, "description")?;
        object_id(base_commit, "base_commit")?;
        nonblank(policy_id, "policy_id")?;
        if let Some(language) = &spec.target_language {
            nonblank(language, "target_language")?;
        }
        if let Some(platform) = &spec.target_platform {
            nonblank(platform, "target_platform")?;
        }
        for constraint in &spec.constraints {
            nonblank(constraint, "constraint")?;
        }
        for reference in &spec.references {
            nonblank(reference, "reference")?;
        }
        if spec.acceptance_criteria.is_empty() {
            return Err(AcceptanceError::IncompleteResults);
        }
        for text in &spec.acceptance_criteria {
            nonblank(text, "criterion text")?;
        }
        Ok(Self {
            schema_version: CONTRACT_VERSION,
            spec: spec.clone(),
            base_commit: base_commit.into(),
            policy_id: policy_id.into(),
            criteria: spec
                .acceptance_criteria
                .iter()
                .enumerate()
                .map(|(index, text)| FrozenCriterion {
                    id: format!("criterion-{}", index + 1),
                    text: text.clone(),
                })
                .collect(),
        })
    }
    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }
    pub fn spec(&self) -> &NLSpec {
        &self.spec
    }
    pub fn base_commit(&self) -> &str {
        &self.base_commit
    }
    pub fn policy_id(&self) -> &str {
        &self.policy_id
    }
    pub fn criterion_ids(&self) -> Vec<&str> {
        self.criteria
            .iter()
            .map(|criterion| criterion.id.as_str())
            .collect()
    }

    /// All criteria must be passed with explicit evaluator/reference claims.
    /// Incomplete reports may be transported but are never accepted.
    pub fn validate_evidence(
        &self,
        evidence: &CriterionEvidence,
        expected_candidate_tree: &str,
    ) -> Result<(), AcceptanceError> {
        version(evidence.schema_version)?;
        object_id(expected_candidate_tree, "expected_candidate_tree")?;
        if !same_contract(self, &evidence.contract) {
            return Err(AcceptanceError::ContractMismatch);
        }
        if evidence.candidate_tree != expected_candidate_tree {
            return Err(AcceptanceError::CandidateTreeMismatch);
        }
        if evidence.results.len() != self.criteria.len() {
            return Err(AcceptanceError::IncompleteResults);
        }
        let expected: HashSet<&str> = self.criteria.iter().map(|c| c.id.as_str()).collect();
        let mut seen = HashSet::new();
        for result in &evidence.results {
            if !expected.contains(result.criterion_id.as_str())
                || !seen.insert(result.criterion_id.as_str())
            {
                return Err(AcceptanceError::InvalidCriterion {
                    criterion_id: result.criterion_id.clone(),
                });
            }
            result.validate()?;
            if result.status != CriterionStatus::Passed {
                return Err(AcceptanceError::CriterionNotPassed {
                    criterion_id: result.criterion_id.clone(),
                });
            }
        }
        Ok(())
    }
}

fn same_contract(a: &AcceptanceContract, b: &AcceptanceContract) -> bool {
    a.schema_version == b.schema_version
        && a.base_commit == b.base_commit
        && a.policy_id == b.policy_id
        && a.criteria == b.criteria
        && a.spec.description == b.spec.description
        && a.spec.target_language == b.spec.target_language
        && a.spec.target_platform == b.spec.target_platform
        && a.spec.constraints == b.spec.constraints
        && a.spec.acceptance_criteria == b.spec.acceptance_criteria
        && a.spec.references == b.spec.references
}

// Strict contract-specific wire spec avoids breaking permissive legacy NLSpec.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpecWire {
    description: String,
    #[serde(deserialize_with = "required_option")]
    target_language: Option<String>,
    #[serde(deserialize_with = "required_option")]
    target_platform: Option<String>,
    constraints: Vec<String>,
    acceptance_criteria: Vec<String>,
    references: Vec<String>,
}
fn required_option<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(d)
}
impl From<SpecWire> for NLSpec {
    fn from(w: SpecWire) -> Self {
        Self {
            description: w.description,
            target_language: w.target_language,
            target_platform: w.target_platform,
            constraints: w.constraints,
            acceptance_criteria: w.acceptance_criteria,
            references: w.references,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContractWire {
    schema_version: u32,
    spec: SpecWire,
    base_commit: String,
    policy_id: String,
    criteria: Vec<FrozenCriterion>,
}
impl<'de> Deserialize<'de> for AcceptanceContract {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let w = ContractWire::deserialize(d)?;
        version(w.schema_version).map_err(serde::de::Error::custom)?;
        let contract = Self::new(&w.spec.into(), &w.base_commit, &w.policy_id)
            .map_err(serde::de::Error::custom)?;
        if contract.criteria != w.criteria {
            return Err(serde::de::Error::custom(
                AcceptanceError::CriterionMappingMismatch,
            ));
        }
        Ok(contract)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CriterionStatus {
    Passed,
    Failed,
    Unverified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CriterionResult {
    criterion_id: String,
    status: CriterionStatus,
    evaluator_id: String,
    evidence_refs: Vec<String>,
}
impl CriterionResult {
    pub fn new(
        criterion_id: impl Into<String>,
        status: CriterionStatus,
        evaluator_id: impl Into<String>,
        evidence_refs: Vec<String>,
    ) -> Result<Self, AcceptanceError> {
        let result = Self {
            criterion_id: criterion_id.into(),
            status,
            evaluator_id: evaluator_id.into(),
            evidence_refs,
        };
        result.validate()?;
        Ok(result)
    }
    fn validate(&self) -> Result<(), AcceptanceError> {
        nonblank(&self.criterion_id, "criterion_id")?;
        // Unverified permits no assessment; a nonempty assessment still has to
        // be internally usable rather than carrying blank reference strings.
        let assessed = self.status != CriterionStatus::Unverified
            || !self.evaluator_id.is_empty()
            || !self.evidence_refs.is_empty();
        if assessed
            && (self.evaluator_id.trim().is_empty()
                || self.evidence_refs.is_empty()
                || self.evidence_refs.iter().any(|r| r.trim().is_empty()))
        {
            return Err(AcceptanceError::MissingAssessment {
                criterion_id: self.criterion_id.clone(),
            });
        }
        Ok(())
    }
    pub fn criterion_id(&self) -> &str {
        &self.criterion_id
    }
    pub fn status(&self) -> &CriterionStatus {
        &self.status
    }
    pub fn evaluator_id(&self) -> &str {
        &self.evaluator_id
    }
    pub fn evidence_refs(&self) -> &[String] {
        &self.evidence_refs
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultWire {
    criterion_id: String,
    status: CriterionStatus,
    evaluator_id: String,
    evidence_refs: Vec<String>,
}
impl<'de> Deserialize<'de> for CriterionResult {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let w = ResultWire::deserialize(d)?;
        Self::new(w.criterion_id, w.status, w.evaluator_id, w.evidence_refs)
            .map_err(serde::de::Error::custom)
    }
}

/// Transport/report representation, including failed, unverified or incomplete
/// reports. Deserializing this type alone never grants acceptance.
#[derive(Debug, Clone, Serialize)]
pub struct CriterionEvidence {
    schema_version: u32,
    contract: AcceptanceContract,
    candidate_tree: String,
    results: Vec<CriterionResult>,
}
impl CriterionEvidence {
    pub fn new(
        contract: &AcceptanceContract,
        candidate_tree: impl Into<String>,
        results: Vec<CriterionResult>,
    ) -> Result<Self, AcceptanceError> {
        let candidate_tree = candidate_tree.into();
        object_id(&candidate_tree, "candidate_tree")?;
        for result in &results {
            result.validate()?;
        }
        Ok(Self {
            schema_version: CONTRACT_VERSION,
            contract: contract.clone(),
            candidate_tree,
            results,
        })
    }
    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }
    pub fn contract(&self) -> &AcceptanceContract {
        &self.contract
    }
    pub fn candidate_tree(&self) -> &str {
        &self.candidate_tree
    }
    pub fn results(&self) -> &[CriterionResult] {
        &self.results
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceWire {
    schema_version: u32,
    contract: AcceptanceContract,
    candidate_tree: String,
    results: Vec<CriterionResult>,
}
impl<'de> Deserialize<'de> for CriterionEvidence {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let w = EvidenceWire::deserialize(d)?;
        version(w.schema_version).map_err(serde::de::Error::custom)?;
        Self::new(&w.contract, w.candidate_tree, w.results).map_err(serde::de::Error::custom)
    }
}
