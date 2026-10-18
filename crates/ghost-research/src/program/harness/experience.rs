use super::Policy;
use crate::contracts::CandidateConfig;
use crate::evidence::ArtifactRef;
use crate::pilot::wire::Summary;
use crate::program::{bundle, ProgramResult, MAX_BYTES};
use crate::{adapters::artifact_store::FileArtifactStore, ports::ArtifactStore};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;
pub(super) mod evidence;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Experience {
    pub source_study: String,
    pub source_report: ArtifactRef,
    pub source_manifest: ArtifactRef,
    pub config: CandidateConfig,
    pub baseline_config: CandidateConfig,
    pub baseline: Summary,
    pub candidate: Summary,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Frozen {
    pub policy: Policy,
    pub experience: Vec<Experience>,
}

pub fn capture(root: &Path, id: &str, policy: Policy, max: u32) -> ProgramResult<Vec<u8>> {
    policy.validate(max)?;
    bundle::validate_path(root)?;
    if !policy.experience_studies.is_empty() && !root.is_dir() {
        return Err("experience requires an existing source store".into());
    }
    let mut experience = Vec::new();
    for source in &policy.experience_studies {
        if source == id {
            return Err("a study cannot import its own experience".into());
        }
        let (snapshot, _) = bundle::load(root, source)?;
        let ledger = crate::campaign::project(&snapshot)?;
        let status = crate::program::status(root, source)?;
        if snapshot.status() != crate::state::StudyStatus::Completed
            || ledger
                .attempts
                .values()
                .any(|a| !a.observed || !a.successful || a.unknown_effect)
        {
            return Err("experience requires a completed successful source study".into());
        }
        experience.push(evidence::derive(
            root,
            source,
            ledger.report.as_ref().ok_or("missing source report")?,
            ledger.manifest.as_ref().ok_or("missing source manifest")?,
            &status["report"],
        )?);
    }
    let bytes = serde_json::to_vec(&Frozen { policy, experience })?;
    if bytes.len() > 65_536 {
        return Err("harness library exceeds frozen byte budget".into());
    }
    Ok(bytes)
}

pub fn validate_frozen(
    root: &Path,
    bundle: &bundle::Bundle,
    max: u32,
) -> ProgramResult<Option<Frozen>> {
    let Some(reference) = bundle.files.get("harness.json") else {
        return Ok(None);
    };
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
    let frozen: Frozen = crate::parse_strict(&artifacts.read(reference)?, 65_536)?;
    frozen.policy.validate(max)?;
    if frozen.experience.len() != frozen.policy.experience_studies.len() {
        return Err("harness library membership mismatch".into());
    }
    for (entry, id) in frozen
        .experience
        .iter()
        .zip(&frozen.policy.experience_studies)
    {
        if &entry.source_study != id {
            return Err("harness library source mismatch".into());
        }
        let report: Value = crate::parse_strict(&artifacts.read(&entry.source_report)?, MAX_BYTES)?;
        let expected = evidence::derive(
            root,
            id,
            &entry.source_report,
            &entry.source_manifest,
            &report,
        )?;
        if serde_json::to_value(entry)? != serde_json::to_value(expected)? {
            return Err("harness experience differs from frozen source evidence".into());
        }
    }
    if let Some(hidden) = bundle.files.get("confirmation.json") {
        let hidden = artifacts.read(hidden)?;
        let selection = bundle
            .files
            .get("benchmark.json")
            .map(|r| artifacts.read(r))
            .transpose()?;
        let exploration = bundle
            .files
            .get("exploration.json")
            .map(|r| artifacts.read(r))
            .transpose()?;
        super::exposure::protect(
            root,
            &frozen,
            &hidden,
            selection.as_deref(),
            exploration.as_deref(),
        )?;
    }
    Ok(Some(frozen))
}

pub fn report(
    root: &Path,
    bundle: &bundle::Bundle,
    max: u32,
    value: &Value,
) -> ProgramResult<Option<Value>> {
    let Some(frozen) = validate_frozen(root, bundle, max)? else {
        return Ok(None);
    };
    Ok(Some(
        json!({"method":"propose_probe_compose_v1", "component":"registered_context_selection_config",
        "policy":frozen.policy, "imported_experience":frozen.experience.iter().map(evidence::advice).collect::<Vec<_>>(),
        "baseline_retained":value.get("selected_candidate_index").map(Value::is_null),
        "experience_available":value["status"] == "completed" && value["selected_candidate_index"].is_u64() && value["reproduction"]["matches"] == true,
        "real_model_qualified":false,"automatic_adoption":false,
        "scope":"configuration-component engineering, not full worker-profile optimization or scientific efficacy"}),
    ))
}
