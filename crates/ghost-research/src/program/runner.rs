use super::{bundle, event, ProgramResult, MAX_BYTES, SNAPSHOT_BYTES};
use crate::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use crate::campaign::{project, CampaignEvent, Purpose};
use crate::compare;
use crate::contracts::FindingDecision;
use crate::pilot::wire::Scores;
use crate::ports::ArtifactStore;
use crate::state::{StudyEvent, StudyStatus};
use std::path::PathBuf;
use std::time::Instant;
pub struct RunOptions {
    pub store: PathBuf,
    pub study_id: String,
    pub allow_trusted_local: bool,
}
pub(super) use super::context::Context;
pub async fn run(options: RunOptions) -> ProgramResult<serde_json::Value> {
    if !options.allow_trusted_local {
        return Err(
            "run requires --allow-trusted-local; process supervision is NOT sandbox isolation"
                .into(),
        );
    }
    let root = options.store.canonicalize()?;
    let (snapshot, bundle) = bundle::load(&root, &options.study_id)?;
    if snapshot.status() != StudyStatus::Created {
        return Err("run refuses replay: study already started or is terminal; inspect status and use separately authorized linked reproduction".into());
    }
    if project(&snapshot)?.report_capacity != snapshot.plan().budgets.max_output_bytes {
        return Err("legacy accounting is inspection-only; initialize a new budgeted study".into());
    }
    let store = FileStudyStore::open(&root, SNAPSHOT_BYTES)?;
    let owner = store.try_own(&options.study_id)?;
    let mut cx = Context {
        root,
        id: options.study_id,
        store,
        owner,
        snapshot,
        bundle,
        live: Instant::now(),
    };
    cx.apply(StudyEvent::Begin)?;
    fault("after_begin");
    let outcome = campaign(&mut cx).await;
    if super::control::retry(|| cx.store.load(&cx.id), false)?.status() == StudyStatus::Cancelled {
        return Ok(
            serde_json::json!({"study_id":cx.id,"status":"cancelled","finding":{"decision":"defer","adoption_eligible":false},"evidence_preserved":true}),
        );
    }
    let report = match outcome {
        Ok(v) => v,
        Err(error) => {
            serde_json::json!({"schema_version":1,"study_id":cx.id,"status":"failed","claim_scope":cx.snapshot.plan().claim_scope,"finding":{"decision":"defer","adoption_eligible":false,"reasons":["execution_or_integrity_failure"]},"error":error.to_string(),"unknown_effect":project(&cx.snapshot)?.attempts.values().any(|a|a.unknown_effect),"automatic_replay":false})
        }
    };
    let artifacts = FileArtifactStore::open(cx.root.join("artifacts"), MAX_BYTES)?;
    let reference = artifacts.put(&serde_json::to_vec(&report)?)?;
    fault("before_finding");
    cx.apply(event(CampaignEvent::Conclude { report: reference }))?;
    fault("after_finding");
    Ok(report)
}
async fn campaign(cx: &mut Context) -> ProgramResult<serde_json::Value> {
    let baseline_config = cx.bundle.baseline.clone();
    let baseline = cx
        .trial(
            "baseline",
            &baseline_config,
            Purpose::Baseline,
            "benchmark.json",
        )
        .await?;
    let mut observations = Vec::new();
    let mut best: Option<(usize, Scores)> = None;
    if let Some(base) = &baseline {
        for (index, config) in cx.bundle.candidates.clone().iter().enumerate() {
            let id = format!("candidate-{index:03}");
            let score = cx
                .trial(&id, config, Purpose::Selection, "benchmark.json")
                .await?;
            let decision = cx.comparison(baseline.clone(), score.clone(), false, false)?;
            if let Some(value) = &score {
                if compare::selection_improves(base, value)
                    && best.as_ref().is_none_or(|(_, s)| {
                        value.summary.macro_obligation_recall > s.summary.macro_obligation_recall
                    })
                {
                    best = Some((index, value.clone()));
                }
            }
            observations
                .push(serde_json::json!({"trial_id":id,"scores":score,"comparison":decision}));
        }
    }
    let selected = best.as_ref().map(|(index, _)| *index);
    let config = selected
        .map(|index| cx.bundle.candidates[index].clone())
        .unwrap_or(baseline_config);
    let mut confirmed = false;
    if best.is_some() && cx.bundle.files.contains_key("confirmation.json") {
        confirmed = super::confirmation::confirm(cx, &config).await?;
    }
    let dataset = if confirmed {
        "confirmation.json"
    } else {
        "benchmark.json"
    };
    let reproduced = if baseline.is_some() {
        cx.trial("reproduction", &config, Purpose::Reproduction, dataset)
            .await?
    } else {
        None
    };
    let expected = if confirmed {
        super::confirmation::expected(cx)?
    } else {
        best.as_ref().map(|(_, s)| s).or(baseline.as_ref()).cloned()
    };
    let matches = match (&expected, &reproduced) {
        (Some(a), Some(b)) => serde_json::to_value(a)? == serde_json::to_value(b)?,
        _ => false,
    };
    if confirmed {
        super::confirmation::finish(cx, &config, matches)?;
    }
    let finding = if let Some((_, score)) = &best {
        cx.comparison(baseline.clone(), Some(score.clone()), matches, confirmed)?
    } else {
        crate::compare::ComparisonDecision {
            decision: FindingDecision::Defer,
            reasons: vec![if baseline.is_some() {
                "no_admitted_candidate"
            } else {
                "failed_baseline"
            }
            .into()],
            adoption_eligible: false,
        }
    };
    let ledger = project(&cx.snapshot)?;
    let execution_status = if ledger
        .attempts
        .values()
        .any(|a| a.unknown_effect || !a.observed)
    {
        "blocked_unknown_effect"
    } else if baseline.is_none() || !matches || ledger.attempts.values().any(|a| !a.successful) {
        "failed"
    } else {
        "completed"
    };
    let trials=ledger.attempts.iter().map(|(id,a)|serde_json::json!({"trial_id":id,"purpose":a.purpose,"candidate_digest":a.candidate_digest,"successful":a.successful,"unknown_effect":a.unknown_effect,"reserved_bytes":a.reserved_bytes,"artifacts":a.artifacts})).collect::<Vec<_>>();
    Ok(
        serde_json::json!({"schema_version":1,"study_id":cx.id,"status":execution_status,"claim_scope":cx.snapshot.plan().claim_scope,"evidence_kind":"fixture_conformance","finding":finding,"baseline":baseline,"candidates":observations,"selected_candidate_index":selected,"reproduction":{"executed":reproduced.is_some(),"matches":matches,"scores":reproduced},"confirmation":confirmed,"trials":trials,"manifest":ledger.manifest,"reserved_bytes":ledger.reserved_bytes(),"controller_network_calls":0,"controller_model_calls":0,"subprocess_network_model_activity":"unmeasured","limitations":["trusted cooperative local execution, not hostile-code isolation","runtime executable pinned; full OS/stdlib not hermetic","fixture conformance is not scientific discovery","no automatic consumer adoption","no hardware power-loss guarantee"]}),
    )
}
pub(super) fn fault(name: &str) {
    if std::env::var("GHOST_RESEARCH_TEST_FAILPOINT").as_deref() == Ok(name) {
        std::process::exit(86);
    }
}
