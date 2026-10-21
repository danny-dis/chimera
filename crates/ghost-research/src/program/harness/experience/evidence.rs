use super::Experience;
use crate::adapters::artifact_store::FileArtifactStore;
use crate::contracts::CandidateConfig;
use crate::evidence::ArtifactRef;
use crate::identity::artifact_digest;
use crate::pilot::wire::Scores;
use crate::ports::ArtifactStore;
use crate::program::{bundle, ProgramResult, MAX_BYTES};
use serde_json::{json, Value};
use std::path::Path;

pub(in crate::program::harness) fn advice(entry: &Experience) -> Value {
    json!({"source_study":entry.source_study,"config":entry.config,"baseline_config":entry.baseline_config,
        "baseline_scores":entry.baseline,"candidate_scores":entry.candidate,
        "cue":"registered context-selection configuration",
        "lesson":"A measured development improvement reconstructed in this source study; transfer is unproven",
        "source_report_digest":entry.source_report.digest})
}

pub(super) fn derive(
    root: &Path,
    id: &str,
    report_ref: &ArtifactRef,
    manifest_ref: &ArtifactRef,
    report: &Value,
) -> ProgramResult<Experience> {
    if report["study_id"] != id
        || report["status"] != "completed"
        || report["reproduction"]["matches"] != true
    {
        return Err("experience requires a completed reconstructed improvement".into());
    }
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
    let stored: Value = crate::parse_strict(&artifacts.read(report_ref)?, MAX_BYTES)?;
    if stored != *report {
        return Err("source report identity mismatch".into());
    }
    let source: bundle::Bundle = crate::parse_strict(&artifacts.read(manifest_ref)?, MAX_BYTES)?;
    for (name, expected) in [
        (
            "ranker.py",
            include_bytes!("../../../../../../research/context-selection/ranker.py").as_slice(),
        ),
        (
            "evaluator.py",
            include_bytes!("../../../../../../research/context-selection/evaluator.py").as_slice(),
        ),
        (
            "protocol.py",
            include_bytes!("../../../../../../research/context-selection/protocol.py").as_slice(),
        ),
    ] {
        if artifacts.read(source.files.get(name).ok_or("source script absent")?)? != expected {
            return Err("experience requires the registered unchanged workload/evaluator".into());
        }
    }
    let selection_ref = source
        .files
        .get("benchmark.json")
        .ok_or("source benchmark absent")?;
    let benchmark = crate::program::input::benchmark(&artifacts.read(selection_ref)?)?;
    let baseline = Scores::checked(
        &serde_json::to_vec(&report["baseline"])?,
        &benchmark,
        &selection_ref.digest,
    )?;
    let index = report["selected_candidate_index"]
        .as_u64()
        .ok_or("source retained baseline, not an improvement")? as usize;
    let candidate = report["candidates"]
        .as_array()
        .and_then(|a| a.get(index))
        .ok_or("selected source candidate missing")?;
    let config: CandidateConfig = serde_json::from_value(candidate["config"].clone())?;
    let score = Scores::checked(
        &serde_json::to_vec(&candidate["scores"])?,
        &benchmark,
        &selection_ref.digest,
    )?;
    if !crate::compare::selection_improves(&baseline, &score) {
        return Err("source has no independently measured development improvement".into());
    }
    check_trial(
        &artifacts,
        report,
        "baseline",
        &source.baseline,
        &report["baseline"],
    )?;
    check_trial(
        &artifacts,
        report,
        candidate["trial_id"].as_str().ok_or("missing trial id")?,
        &config,
        &candidate["scores"],
    )?;
    let reproduction = &report["reproduction"]["scores"];
    let reproduction_digest = reproduction["benchmark_digest"]
        .as_str()
        .ok_or("missing reproduction scores")?;
    // A selected finalist uses the captured confirmation schedule even when its
    // confirmation comparison finds no improvement.
    let dataset = if source.files.contains_key("confirmation.json") {
        "confirmation.json"
    } else {
        "benchmark.json"
    };
    let dataset_ref = source
        .files
        .get(dataset)
        .ok_or("missing reproduction dataset")?;
    if dataset_ref.digest.as_str() != reproduction_digest {
        return Err("reproduction dataset mismatch".into());
    }
    let replay_benchmark = crate::program::input::benchmark(&artifacts.read(dataset_ref)?)?;
    Scores::checked(
        &serde_json::to_vec(reproduction)?,
        &replay_benchmark,
        &dataset_ref.digest,
    )?;
    if dataset == "benchmark.json" && *reproduction != candidate["scores"] {
        return Err("reproduction does not equal selected measured result".into());
    }
    check_trial(&artifacts, report, "reproduction", &config, reproduction)?;
    Ok(Experience {
        source_study: id.into(),
        source_report: report_ref.clone(),
        source_manifest: manifest_ref.clone(),
        config,
        baseline_config: source.baseline,
        baseline: baseline.summary,
        candidate: score.summary,
    })
}

fn check_trial(
    artifacts: &FileArtifactStore,
    report: &Value,
    id: &str,
    config: &CandidateConfig,
    expected: &Value,
) -> ProgramResult<()> {
    let trials = report["trials"].as_array().ok_or("missing source trials")?;
    if trials
        .iter()
        .any(|t| t["successful"] != true || t["unknown_effect"] != false)
    {
        return Err("failed or uncertain source trial cannot teach a success lesson".into());
    }
    let matching = trials
        .iter()
        .filter(|t| t["trial_id"] == id)
        .collect::<Vec<_>>();
    if matching.len() != 1 {
        return Err("missing or ambiguous source trial".into());
    }
    let trial = matching[0];
    let config_bytes = serde_json::to_vec(config)?;
    if trial["candidate_digest"] != artifact_digest(&config_bytes).as_str() {
        return Err("source trial configuration mismatch".into());
    }
    let refs: Vec<ArtifactRef> = serde_json::from_value(trial["artifacts"].clone())?;
    if refs.is_empty() || refs.len() > 64 {
        return Err("invalid source evidence inventory".into());
    }
    let mut score_found = false;
    let mut config_found = false;
    for reference in refs {
        let bytes = artifacts.read(&reference)?;
        config_found |= bytes == config_bytes;
        if let Ok(value) = crate::parse_strict::<Value>(&bytes, MAX_BYTES) {
            score_found |= value == *expected;
        }
    }
    if !score_found || !config_found {
        return Err("source lacks exact retained configuration/score evidence".into());
    }
    Ok(())
}
