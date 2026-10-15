use super::{bundle, event, now_ms, ProgramResult, RunOptions, MAX_BYTES, SNAPSHOT_BYTES};
use crate::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use crate::campaign::{project, CampaignEvent};
use crate::ports::ArtifactStore;
use crate::state::StudyStatus;
use std::path::Path;
pub async fn reproduce(
    root: &Path,
    id: &str,
    replication_id: &str,
    allow: bool,
) -> ProgramResult<serde_json::Value> {
    if !allow {
        return Err("reproduction requires --allow-trusted-local".into());
    }
    if id == replication_id {
        return Err("replication must have a new study identity".into());
    }
    let (snapshot, mut frozen) = bundle::load(root, id)?;
    let ledger = project(&snapshot)?;
    if !matches!(
        snapshot.status(),
        StudyStatus::Deferred | StudyStatus::Completed
    ) || ledger.report.is_none()
    {
        return Err("only an immutable terminal finding can be manually replicated".into());
    }
    if ledger
        .attempts
        .values()
        .any(|a| a.unknown_effect || !a.observed)
    {
        return Err(
            "unknown-effect attempt blocks replay until external process reconciliation".into(),
        );
    }
    frozen.parent_study = Some(id.into());
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
    let bytes = serde_json::to_vec(&frozen)?;
    let manifest = artifacts.put(&bytes)?;
    let total = frozen.files.values().map(|r| r.byte_len).sum::<u64>() + bytes.len() as u64;
    let store = FileStudyStore::open(root, SNAPSHOT_BYTES)?;
    let mut plan = snapshot.plan().clone();
    plan.study_id = replication_id.into();
    let new = store.create(plan)?;
    {
        let owner = store.try_own(replication_id)?;
        store.apply(
            &owner,
            new.revision(),
            event(CampaignEvent::Configure {
                manifest,
                started_ms: now_ms()?,
                evidence_limit: 1024 * MAX_BYTES as u64,
                bundle_bytes: total,
            }),
        )?;
    }
    let mut result = super::run(RunOptions {
        store: root.into(),
        study_id: replication_id.into(),
        allow_trusted_local: allow,
    })
    .await?;
    result["parent_study"] = id.into();
    result["original_finding_mutated"] = false.into();
    Ok(result)
}
