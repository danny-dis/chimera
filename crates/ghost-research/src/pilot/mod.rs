mod process;
pub mod wire;

use crate::contracts::{CandidateConfig, CandidateSearchSpace};
use crate::{identity::artifact_digest, parse_strict};
use ghost_storage::StableLock;
use process::{execute, read_bounded, write_new, write_record};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use wire::{Benchmark, PilotResult, Scores, MAX_BYTES};

pub struct PilotOptions {
    pub benchmark_root: PathBuf,
    pub python: PathBuf,
    pub output: PathBuf,
    pub allow_trusted_local: bool,
}

struct Bundle {
    root: PathBuf,
    benchmark: Benchmark,
    benchmark_digest: crate::contracts::Digest,
    input_digest: crate::contracts::Digest,
    scripts: BTreeMap<String, crate::contracts::Digest>,
    baseline: CandidateConfig,
    candidates: Vec<CandidateConfig>,
    python: PathBuf,
}

fn prepare(options: &PilotOptions) -> PilotResult<Bundle> {
    if !options.allow_trusted_local {
        return Err("pilot requires --allow-trusted-local; this is NOT a sandbox".into());
    }
    if !options.python.is_absolute() {
        return Err("--python must name an absolute native executable path".into());
    }
    let python = options.python.canonicalize()?;
    let root = options.benchmark_root.canonicalize()?;
    let benchmark_bytes = read_bounded(&root.join("benchmark.json"))?;
    let benchmark: Benchmark = parse_strict(&benchmark_bytes, MAX_BYTES)?;
    benchmark.validate()?;
    let baseline: CandidateConfig =
        parse_strict(&read_bounded(&root.join("baseline.json"))?, MAX_BYTES)?;
    let space: CandidateSearchSpace =
        parse_strict(&read_bounded(&root.join("search-space.json"))?, MAX_BYTES)?;
    if space.candidates.len() > 16 {
        return Err("pilot permits at most sixteen candidates".into());
    }
    let mut scripts = BTreeMap::new();
    let mut script_bytes = BTreeMap::new();
    for entry in std::fs::read_dir(&root)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "py") {
            if std::fs::symlink_metadata(&path)?.file_type().is_symlink() {
                return Err("linked scripts are unsupported".into());
            }
            let name = path
                .file_name()
                .ok_or("script name unavailable")?
                .to_str()
                .ok_or("non-UTF8 script name")?
                .to_owned();
            let bytes = read_bounded(&path)?;
            scripts.insert(name.clone(), artifact_digest(&bytes));
            script_bytes.insert(name, bytes);
        }
    }
    if !scripts.contains_key("ranker.py")
        || !scripts.contains_key("evaluator.py")
        || scripts.len() > 16
    {
        return Err("pilot needs bounded registered ranker.py/evaluator.py sources".into());
    }
    let interpreter_digest = artifact_digest(&read_bounded(&python)?);
    if let Some(parent) = options
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::create_dir(&options.output)?;
    let output = options.output.canonicalize()?;
    let bundle_root = output.join("bundle");
    std::fs::create_dir(&bundle_root)?;
    for (name, bytes) in script_bytes {
        write_new(&bundle_root.join(name), &bytes)?;
    }
    write_new(&bundle_root.join("benchmark.json"), &benchmark_bytes)?;
    let input_bytes = serde_json::to_vec_pretty(&benchmark.ranker_input())?;
    write_new(&bundle_root.join("ranker-input.json"), &input_bytes)?;
    write_record(
        &output,
        "started",
        &serde_json::json!({
            "schema_version":1,"status":"started","evidence_kind":"fixture_conformance",
            "benchmark_digest":artifact_digest(&benchmark_bytes),"scripts":scripts,"interpreter_digest":interpreter_digest,
            "limitations":["pilot, not GR-M0 acceptance","no confirmation registry","runtime not fully reconstructed","same-user trusted execution, not hostile-code isolation","no adoption authority"]
        }),
    )?;
    Ok(Bundle {
        root: bundle_root,
        benchmark,
        benchmark_digest: artifact_digest(&benchmark_bytes),
        input_digest: artifact_digest(&input_bytes),
        scripts,
        baseline,
        candidates: space.candidates,
        python,
    })
}

async fn trial(
    bundle: &Bundle,
    output: &Path,
    id: &str,
    config: &CandidateConfig,
) -> PilotResult<Scores> {
    verify_bundle(bundle)?;
    let directory = output.join(id);
    std::fs::create_dir(&directory)?;
    let config_bytes = serde_json::to_vec_pretty(config)?;
    let config_digest = artifact_digest(&config_bytes);
    write_new(&directory.join("config.json"), &config_bytes)?;
    execute(
        &bundle.python,
        &bundle.root.join("ranker.py"),
        &[
            bundle.root.join("ranker-input.json"),
            directory.join("config.json"),
            directory.join("selections.json"),
        ],
        &["--input", "--config", "--output"],
        &directory,
        "ranker",
        Duration::from_secs(10),
    )
    .await?;
    let selections = read_bounded(&directory.join("selections.json"))?;
    execute(
        &bundle.python,
        &bundle.root.join("evaluator.py"),
        &[
            bundle.root.join("benchmark.json"),
            directory.join("selections.json"),
            directory.join("scores.json"),
        ],
        &["--benchmark", "--selections", "--output"],
        &directory,
        "evaluator",
        Duration::from_secs(10),
    )
    .await?;
    let score_bytes = read_bounded(&directory.join("scores.json"))?;
    let scores = Scores::checked(&score_bytes, &bundle.benchmark, &bundle.benchmark_digest)?;
    verify_bundle(bundle)?;
    if artifact_digest(&read_bounded(&directory.join("config.json"))?) != config_digest
        || read_bounded(&directory.join("selections.json"))? != selections
    {
        return Err("executed configuration or selections changed during pilot".into());
    }
    write_record(
        &directory,
        "trial",
        &serde_json::json!({
            "schema_version":1,"trial_id":id,"status":"completed","candidate_digest":artifact_digest(&serde_json::to_vec(config)?),
            "config_file_digest":config_digest,"input_digest":bundle.input_digest,
            "selections_digest":artifact_digest(&selections),"scores_digest":artifact_digest(&score_bytes),
            "benchmark_digest":bundle.benchmark_digest,"scripts":bundle.scripts
        }),
    )?;
    Ok(scores)
}

fn verify_bundle(bundle: &Bundle) -> PilotResult<()> {
    for (name, digest) in &bundle.scripts {
        if artifact_digest(&read_bounded(&bundle.root.join(name))?) != *digest {
            return Err("registered script changed during pilot".into());
        }
    }
    if artifact_digest(&read_bounded(&bundle.root.join("benchmark.json"))?)
        != bundle.benchmark_digest
    {
        return Err("benchmark changed during pilot".into());
    }
    if artifact_digest(&read_bounded(&bundle.root.join("ranker-input.json"))?)
        != bundle.input_digest
    {
        return Err("ranker workload changed during pilot".into());
    }
    Ok(())
}

pub fn improves(baseline: &Scores, candidate: &Scores) -> bool {
    if baseline.benchmark_digest != candidate.benchmark_digest {
        return false;
    }
    let base = &baseline.summary;
    let value = &candidate.summary;
    value.macro_obligation_recall > base.macro_obligation_recall
        && value.fully_satisfied_obligations > base.fully_satisfied_obligations
        && value.negative_false_positive_count <= base.negative_false_positive_count
        && base
            .cohort_recalls
            .iter()
            .all(|(name, score)| value.cohort_recalls.get(name).is_some_and(|v| v >= score))
}

async fn campaign(bundle: &Bundle, output: &Path) -> PilotResult<serde_json::Value> {
    let _owner = StableLock::try_acquire(&output.join(".runner.lock"))?;
    let baseline = trial(bundle, output, "baseline", &bundle.baseline).await?;
    let mut observations = Vec::new();
    let mut best: Option<(usize, Scores)> = None;
    for (index, config) in bundle.candidates.iter().enumerate() {
        let id = format!("candidate-{index:03}");
        let scores = trial(bundle, output, &id, config).await?;
        let improved = improves(&baseline, &scores);
        if improved
            && best.as_ref().is_none_or(|(_, b)| {
                scores.summary.macro_obligation_recall > b.summary.macro_obligation_recall
            })
        {
            best = Some((index, scores.clone()));
        }
        observations.push(serde_json::json!({"trial_id":id,"candidate":config,"scores":scores,"observed_improvement":improved,
            "scoped_decision":if improved {"DEFER"} else {"REJECT"}}));
    }
    let (reproduction, selected) = if let Some((index, expected)) = &best {
        let result = trial(bundle, output, "reproduction", &bundle.candidates[*index]).await?;
        let matches = serde_json::to_value(&result)? == serde_json::to_value(expected)?;
        (
            serde_json::json!({"executed":true,"matches":matches,"scores":result}),
            Some(*index),
        )
    } else {
        let result = trial(bundle, output, "reproduction", &bundle.baseline).await?;
        let matches = serde_json::to_value(&result)? == serde_json::to_value(&baseline)?;
        (
            serde_json::json!({"executed":true,"candidate":"baseline","matches":matches,"scores":result}),
            None,
        )
    };
    let report = serde_json::json!({
        "schema_version":1,"kind":"offline_fixture_pilot","status":"completed",
        "benchmark_digest":bundle.benchmark_digest,"evidence_kind":"fixture_conformance",
        "baseline":baseline,"candidates":observations,"selected_candidate_index":selected,"reproduction":reproduction,
        "finding":{"decision":"DEFER","adoption_eligible":false,"reasons":["pilot_only","confirmation_registry_and_campaign_recovery_not_implemented","synthetic_conformance_not_discovery"],
            "claim_scope":"Deterministic lexical context selection on the captured synthetic corpus only; not downstream coding quality."},
        "controller_network_calls":0,"controller_model_calls":0,"subprocess_network_model_activity":"unmeasured","full_m0_accepted":false
    });
    write_record(output, "report", &report)?;
    Ok(report)
}

pub async fn run_pilot(options: PilotOptions) -> PilotResult<serde_json::Value> {
    let bundle = prepare(&options)?;
    let output = options.output.canonicalize()?;
    let result = campaign(&bundle, &output).await;
    if let Err(error) = &result {
        write_record(
            &output,
            "failure",
            &serde_json::json!({"schema_version":1,"status":"failed","error":error.to_string(),"adoption_eligible":false}),
        )?;
    }
    result
}
