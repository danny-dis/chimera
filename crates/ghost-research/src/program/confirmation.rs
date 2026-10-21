use super::{bundle, runner::Context, ProgramResult, MAX_BYTES};
use crate::adapters::artifact_store::FileArtifactStore;
use crate::campaign::{project, Purpose};
use crate::confirmation_registry::*;
use crate::contracts::CandidateConfig;
use crate::identity::artifact_digest;
use crate::pilot::wire::{Benchmark, Scores};
use crate::ports::ArtifactStore;
use std::collections::BTreeSet;
pub(super) fn split(bytes: &[u8]) -> ProgramResult<SplitIdentity> {
    let b: Benchmark = crate::parse_strict(bytes, MAX_BYTES)?;
    b.validate()?;
    Ok(SplitIdentity {
        split_digest: artifact_digest(bytes),
        source_digests: b
            .sources
            .iter()
            .map(|s| s.digest.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        task_families: b
            .queries
            .iter()
            .map(|q| q.family.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        case_ids: b.queries.iter().map(|q| q.id.clone()).collect(),
    })
}
fn session(
    cx: &Context,
    config: &CandidateConfig,
) -> ProgramResult<(AdmissionManifest, FrozenSession)> {
    let artifacts = FileArtifactStore::open(cx.root.join("artifacts"), MAX_BYTES)?;
    let bytes = |name: &str| -> ProgramResult<Vec<u8>> {
        Ok(artifacts.read(cx.bundle.files.get(name).ok_or("missing disjoint split")?)?)
    };
    let manifest = AdmissionManifest {
        schema_version: 1,
        benchmark_digest: cx.snapshot.plan().benchmark_digest.clone(),
        bundle_digest: artifact_digest(&serde_json::to_vec(&cx.bundle)?),
        exploration: split(&bytes("exploration.json")?)?,
        selection: split(&bytes("benchmark.json")?)?,
        confirmation: split(&bytes("confirmation.json")?)?,
        evidence_kind: EvidenceKind::FixtureConformance,
        provenance: Provenance {
            creator: "trusted-local-controller".into(),
            known_fixture: true,
            human_exposed: true,
            optimizer_exposed: false,
            external_prior_use: PriorUse::Unknown,
        },
    };
    manifest.validate()?;
    let frozen = FrozenSession {
        schema_version: 1,
        admission_digest: manifest.digest()?,
        study_id: cx.id.clone(),
        campaign_id: cx.id.clone(),
        baseline_digest: cx.snapshot.plan().baseline_digest.clone(),
        finalist_digest: artifact_digest(&serde_json::to_vec(config)?),
        evaluator_digest: cx.snapshot.plan().evaluator_digest.clone(),
        policy_digest: cx.snapshot.plan().policy_digest.clone(),
        schedule: vec![
            ScheduledAccess {
                attempt_id: "confirmation-baseline".into(),
                phase: AccessPhase::Confirmation,
                role: CandidateRole::Baseline,
            },
            ScheduledAccess {
                attempt_id: "confirmation-finalist".into(),
                phase: AccessPhase::Confirmation,
                role: CandidateRole::Finalist,
            },
            ScheduledAccess {
                attempt_id: "reproduction".into(),
                phase: AccessPhase::Reconstruction,
                role: CandidateRole::Finalist,
            },
        ],
    };
    Ok((manifest, frozen))
}
pub async fn confirm(cx: &mut Context, config: &CandidateConfig) -> ProgramResult<bool> {
    let registry = Registry::open(&cx.root, MAX_BYTES)?;
    let (manifest, frozen) = session(cx, config)?;
    let digest = frozen.digest()?;
    cx.apply(super::event(
        crate::campaign::CampaignEvent::FreezeSchedule {
            schedule: crate::campaign::FinalSchedule {
                finalist_digest: frozen.finalist_digest.clone(),
                confirmation_session: Some(frozen.clone()),
            },
        },
    ))?;
    registry.reserve(manifest, frozen.clone())?;
    super::runner::fault("after_confirmation_reservation");
    let baseline_config = cx.bundle.baseline.clone();
    registry.begin_access(
        &cx.id,
        &digest,
        "confirmation-baseline",
        &frozen.baseline_digest,
        AccessPhase::Confirmation,
    )?;
    let baseline = cx
        .trial(
            "confirmation-baseline",
            &baseline_config,
            Purpose::ConfirmationBaseline,
            "confirmation.json",
        )
        .await?;
    registry.finish_access(&cx.id, &digest, "confirmation-baseline", baseline.is_some())?;
    let Some(baseline) = baseline else {
        return Ok(false);
    };
    registry.begin_access(
        &cx.id,
        &digest,
        "confirmation-finalist",
        &frozen.finalist_digest,
        AccessPhase::Confirmation,
    )?;
    let finalist = cx
        .trial(
            "confirmation-finalist",
            config,
            Purpose::ConfirmationFinalist,
            "confirmation.json",
        )
        .await?;
    registry.finish_access(&cx.id, &digest, "confirmation-finalist", finalist.is_some())?;
    let qualifies = finalist
        .as_ref()
        .is_some_and(|s| crate::compare::selection_improves(&baseline, s));
    if finalist.is_some() {
        registry.begin_access(
            &cx.id,
            &digest,
            "reproduction",
            &frozen.finalist_digest,
            AccessPhase::Reconstruction,
        )?;
    }
    Ok(qualifies)
}
pub fn expected(cx: &Context) -> ProgramResult<Option<Scores>> {
    let raw = bundle::read(
        &cx.root
            .join("runs")
            .join(&cx.id)
            .join("confirmation-finalist/scores.json"),
    )?;
    let digest = artifact_digest(&raw);
    let ledger = project(&cx.snapshot)?;
    if !ledger
        .attempts
        .get("confirmation-finalist")
        .is_some_and(|a| a.artifacts.iter().any(|r| r.digest == digest))
    {
        return Err("confirmation score is not bound to authoritative receipt".into());
    }
    let artifacts = FileArtifactStore::open(cx.root.join("artifacts"), MAX_BYTES)?;
    let bytes = artifacts.read(&cx.bundle.files["confirmation.json"])?;
    let benchmark: Benchmark = crate::parse_strict(&bytes, MAX_BYTES)?;
    Ok(Some(Scores::checked(
        &raw,
        &benchmark,
        &artifact_digest(&bytes),
    )?))
}
pub fn finish(cx: &Context, config: &CandidateConfig, success: bool) -> ProgramResult<()> {
    let (_, frozen) = session(cx, config)?;
    Registry::open(&cx.root, MAX_BYTES)?.finish_access(
        &cx.id,
        &frozen.digest()?,
        "reproduction",
        success,
    )?;
    Ok(())
}
