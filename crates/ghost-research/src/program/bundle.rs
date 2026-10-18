use super::{now_ms, ProgramResult, MAX_BYTES, SNAPSHOT_BYTES};
use crate::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use crate::campaign::{project, CampaignEvent};
use crate::contracts::*;
use crate::evidence::ArtifactRef;
use crate::identity::artifact_digest;

use crate::ports::ArtifactStore;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
const POLICY:&[u8]=b"ghost-context-v1: strict recall+obligations gain; no cohort/false-positive regression; paired frozen confirmation; exact reconstruction; fixture never adoption";
fn registered_script(name: &str) -> Option<&'static [u8]> {
    match name {
        "ranker.py" => Some(include_bytes!(
            "../../../../research/context-selection/ranker.py"
        )),
        "evaluator.py" => Some(include_bytes!(
            "../../../../research/context-selection/evaluator.py"
        )),
        "protocol.py" => Some(include_bytes!(
            "../../../../research/context-selection/protocol.py"
        )),
        _ => None,
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bundle {
    pub schema_version: u32,
    pub python: PathBuf,
    pub python_digest: Digest,
    pub baseline: CandidateConfig,
    pub candidates: Vec<CandidateConfig>,
    pub files: BTreeMap<String, ArtifactRef>,
    pub parent_study: Option<String>,
}
pub struct InitOptions {
    pub store: PathBuf,
    pub study_id: String,
    pub benchmark_root: PathBuf,
    pub python: PathBuf,
    pub exploration_root: Option<PathBuf>,
    pub confirmation_root: Option<PathBuf>,
}
pub fn read(path: &Path) -> ProgramResult<Vec<u8>> {
    validate_path(path)?;
    let f = std::fs::File::open(path)?;
    if !f.metadata()?.is_file() || f.metadata()?.len() > MAX_BYTES as u64 {
        return Err("input exceeds file bound or is not regular".into());
    }
    let mut b = Vec::new();
    f.take(MAX_BYTES as u64 + 1).read_to_end(&mut b)?;
    if b.len() > MAX_BYTES {
        return Err("input exceeds byte bound".into());
    }
    Ok(b)
}
pub fn write_new(path: &Path, bytes: &[u8]) -> ProgramResult<()> {
    validate_path(path)?;
    if bytes.len() > MAX_BYTES {
        return Err("output exceeds file bound".into());
    }
    let mut f = OpenOptions::new().create_new(true).write(true).open(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}
pub fn validate_path(path: &Path) -> ProgramResult<()> {
    for p in std::path::absolute(path)?.ancestors() {
        match std::fs::symlink_metadata(p) {
            Ok(m) => {
                #[cfg(windows)]
                let reparse = {
                    use std::os::windows::fs::MetadataExt;
                    m.file_attributes() & 0x400 != 0
                };
                #[cfg(not(windows))]
                let reparse = false;
                if m.file_type().is_symlink() || reparse {
                    return Err("linked execution/bundle paths unsupported".into());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
pub fn init(options: InitOptions) -> ProgramResult<serde_json::Value> {
    init_with_policy(options, None, None)
}
pub fn init_adaptive(
    options: InitOptions,
    policy: crate::campaign::adaptive::AdaptivePolicy,
) -> ProgramResult<serde_json::Value> {
    init_with_policy(options, Some(policy), None)
}
pub fn init_harness(
    options: InitOptions,
    adaptive: crate::campaign::adaptive::AdaptivePolicy,
    harness: super::harness::Policy,
) -> ProgramResult<serde_json::Value> {
    init_with_policy(options, Some(adaptive), Some(harness))
}
fn init_with_policy(
    options: InitOptions,
    adaptive: Option<crate::campaign::adaptive::AdaptivePolicy>,
    harness: Option<super::harness::Policy>,
) -> ProgramResult<serde_json::Value> {
    if !options.python.is_absolute() {
        return Err("--python must be absolute".into());
    }
    let python = options.python.canonicalize()?;
    let python_digest = artifact_digest(&read(&python)?);
    validate_path(&options.benchmark_root)?;
    let root = options.benchmark_root.canonicalize()?;
    let baseline: CandidateConfig =
        crate::parse_strict(&read(&root.join("baseline.json"))?, MAX_BYTES)?;
    // Preserve the nonempty legacy plan schema using a baseline reference only.
    // Adaptive authorization comes exclusively from response-bound proposals;
    // no finite-grid file is consumed or executed in this mode.
    let space: CandidateSearchSpace = if adaptive.is_some() {
        CandidateSearchSpace {
            candidates: vec![baseline.clone()],
        }
    } else {
        crate::parse_strict(&read(&root.join("search-space.json"))?, MAX_BYTES)?
    };
    if space.candidates.len() > 16 {
        return Err("finite grid exceeds sixteen candidates".into());
    }
    let mut captured = BTreeMap::new();
    for name in ["ranker.py", "evaluator.py", "protocol.py", "benchmark.json"] {
        let bytes = read(&root.join(name))?;
        if let Some(registered) = registered_script(name) {
            if bytes != registered {
                return Err("workload/evaluator source is not registered".into());
            }
        }
        captured.insert(name.to_owned(), bytes);
    }
    for (name, other) in [
        ("exploration.json", &options.exploration_root),
        ("confirmation.json", &options.confirmation_root),
    ] {
        if let Some(root) = other {
            let bytes = read(&root.join("benchmark.json"))?;
            super::input::benchmark(&bytes)?;
            captured.insert(name.to_owned(), bytes);
        }
    }
    if options.confirmation_root.is_some() != options.exploration_root.is_some() {
        return Err(
            "confirmation requires separately captured exploration and confirmation roots".into(),
        );
    }
    let benchmark = super::input::benchmark(&captured["benchmark.json"])?;
    let expected_case_ids = benchmark
        .queries
        .iter()
        .map(|q| q.id.clone())
        .collect::<Vec<_>>();
    let expected_cohort_ids = benchmark
        .queries
        .iter()
        .map(|q| q.cohort.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let plan=StudyPlan {
  schema_version:1,study_id:options.study_id.clone(),question:"Does a bounded config improve complete evidence selection without required regressions?".into(),
  claim_scope:"Deterministic context selection on captured conformance data only; not unseen generalization or coding quality".into(),
  evidence_kind:EvidenceKind::FixtureConformance,execution_mode:ExecutionMode::TrustedLocalConfig,
  baseline_digest:artifact_digest(&serde_json::to_vec(&baseline)?),benchmark_digest:artifact_digest(&captured["benchmark.json"]),
  evaluator_digest:artifact_digest(&captured["evaluator.py"]),policy_digest:artifact_digest(POLICY),
  metrics:vec![MetricSpec {name:MetricName::parse("recall")?,unit:MetricUnit::Ratio,direction:MetricDirection::Maximize,bounds:MetricBounds{min:0.0,max:1.0},coverage:CoverageRequirement{min_cases:expected_case_ids.len().try_into()?,min_cohorts:expected_cohort_ids.len().try_into()?}}],
  expected_case_ids,expected_cohort_ids,
  budgets:BudgetLimits {max_trials:adaptive.as_ref().map_or(space.candidates.len() as u32+6, |p| p.max_proposals.saturating_mul(2).saturating_add(6)),max_candidates:adaptive.as_ref().map_or(space.candidates.len() as u32, |p| p.max_proposals),max_wall_time_ms:3_600_000,max_trial_time_ms:30_000,max_context_bytes:benchmark.context_byte_budget as u64,max_output_bytes:MAX_BYTES as u64},
  candidate_search_space:space.clone(),
 };
    plan.validate()?;
    if let Some(policy) = &adaptive {
        policy.validate(&plan)?;
    }
    if let Some(policy) = harness {
        let adaptive = adaptive
            .as_ref()
            .ok_or("harness mode requires an adaptive policy")?;
        let bytes = super::harness::capture(
            &options.store,
            &options.study_id,
            policy,
            adaptive.max_proposals,
        )?;
        super::harness::protect_capture(&options.store, &bytes, &captured)?;
        captured.insert("harness.json".into(), bytes);
    }
    validate_path(&options.store)?;
    let store = FileStudyStore::open(&options.store, SNAPSHOT_BYTES)?;
    let mut files = BTreeMap::new();
    let mut total = 0u64;
    for (name, bytes) in &captured {
        total = total
            .checked_add(bytes.len() as u64)
            .ok_or("bundle sum overflow")?;
        if total > 16 * MAX_BYTES as u64 {
            return Err("bundle admission exceeded".into());
        }
        files.insert(
            name.clone(),
            ArtifactRef {
                digest: artifact_digest(bytes),
                byte_len: bytes.len() as u64,
            },
        );
    }
    let bundle = Bundle {
        schema_version: 1,
        python,
        python_digest,
        baseline,
        candidates: space.candidates,
        files,
        parent_study: None,
    };
    let bytes = serde_json::to_vec(&bundle)?;
    let manifest = ArtifactRef {
        digest: artifact_digest(&bytes),
        byte_len: bytes.len() as u64,
    };
    total += bytes.len() as u64;
    super::runner::fault("before_init_publication");
    let report_capacity = plan.budgets.max_output_bytes;
    store.create_configured_with(plan, || {
        let prepare = || -> ProgramResult<CampaignEvent> {
            let retained = super::materialization::initial(
                &options.store,
                &options.study_id,
                total,
                report_capacity,
            )?;
            let artifacts = FileArtifactStore::open(options.store.join("artifacts"), MAX_BYTES)?;
            for (name, raw) in &captured {
                if artifacts.put(raw)? != bundle.files[name] {
                    return Err("initial artifact identity mismatch".into());
                }
            }
            if artifacts.put(&bytes)? != manifest {
                return Err("initial manifest identity mismatch".into());
            }
            let configuration = CampaignEvent::ConfigureScheduled {
                manifest,
                started_ms: now_ms()?,
                evidence_limit: super::materialization::STORE_LIMIT,
                bundle_bytes: retained,
                confirmation_dataset: bundle
                    .files
                    .get("confirmation.json")
                    .map(|r| r.digest.clone()),
            };
            if let Some(policy) = &adaptive {
                let CampaignEvent::ConfigureScheduled {
                    manifest,
                    started_ms,
                    evidence_limit,
                    bundle_bytes,
                    confirmation_dataset,
                } = configuration
                else {
                    unreachable!()
                };
                Ok(CampaignEvent::ConfigureAdaptive {
                    manifest,
                    started_ms,
                    evidence_limit,
                    bundle_bytes,
                    confirmation_dataset,
                    policy: policy.clone(),
                    adapter_digest: artifact_digest(super::proposer_process::ADAPTER),
                })
            } else {
                Ok(configuration)
            }
        };
        prepare().map_err(|error| std::io::Error::other(error.to_string()).into())
    })?;
    super::runner::fault("after_init_publication");
    super::status(&options.store, &options.study_id)
}
pub fn load(root: &Path, id: &str) -> ProgramResult<(crate::state::StudySnapshot, Bundle)> {
    let snapshot = FileStudyStore::open(root, SNAPSHOT_BYTES)?.load(id)?;
    let ledger = project(&snapshot)?;
    if ledger.adaptive.is_some()
        && ledger.adapter_digest.as_ref()
            != Some(&artifact_digest(super::proposer_process::ADAPTER))
    {
        return Err(
            "frozen proposer adapter differs from this executable; execution refused".into(),
        );
    }
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
    let bundle: Bundle = crate::parse_strict(
        &artifacts.read(ledger.manifest.as_ref().ok_or("missing frozen bundle")?)?,
        MAX_BYTES,
    )?;
    if bundle.schema_version != 1 || bundle.files.len() > 8 {
        return Err("unsupported bundle schema/cardinality".into());
    }
    for name in ["ranker.py", "evaluator.py", "protocol.py", "benchmark.json"] {
        let bytes = artifacts.read(bundle.files.get(name).ok_or("incomplete bundle")?)?;
        if let Some(registered) = registered_script(name) {
            if bytes != registered {
                return Err("frozen evaluator/workload is not registered".into());
            }
        }
    }
    if artifact_digest(&serde_json::to_vec(&bundle.baseline)?) != snapshot.plan().baseline_digest
        || bundle.candidates != snapshot.plan().candidate_search_space.candidates
        || bundle.files["benchmark.json"].digest != snapshot.plan().benchmark_digest
        || bundle.files["evaluator.py"].digest != snapshot.plan().evaluator_digest
        || snapshot.plan().policy_digest != artifact_digest(POLICY)
    {
        return Err("bundle/config/policy identity mismatch".into());
    }
    if bundle.files.contains_key("harness.json") {
        let max = ledger
            .adaptive
            .as_ref()
            .ok_or("harness metadata requires adaptive authority")?
            .max_proposals;
        super::harness::validate_frozen(root, &bundle, max)?;
    }
    Ok((snapshot, bundle))
}
pub fn reconstruct(root: &Path, bundle: &Bundle, destination: &Path) -> ProgramResult<()> {
    validate_path(destination)?;
    std::fs::create_dir(destination)?;
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
    for (name, reference) in &bundle.files {
        if ![
            "ranker.py",
            "evaluator.py",
            "protocol.py",
            "benchmark.json",
            "exploration.json",
            "confirmation.json",
            "harness.json",
        ]
        .contains(&name.as_str())
        {
            return Err("unregistered bundle member".into());
        }
        write_new(&destination.join(name), &artifacts.read(reference)?)?;
    }
    Ok(())
}
