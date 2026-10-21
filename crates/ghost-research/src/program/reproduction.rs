use super::{bundle, now_ms, ProgramResult, RunOptions, MAX_BYTES, SNAPSHOT_BYTES};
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
    if ledger.adaptive.is_some() {
        return Err("adaptive manual replication must freeze the chosen config; rerunning stochastic proposals is not reproduction; use the saved scheduled reconstruction evidence".into());
    }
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

    let store = FileStudyStore::open(root, SNAPSHOT_BYTES)?;
    let mut plan = snapshot.plan().clone();
    plan.study_id = replication_id.into();
    super::runner::fault("before_replication_publication");
    let report_capacity = plan.budgets.max_output_bytes;
    store.create_configured_with(plan, || {
        let prepare = || -> ProgramResult<CampaignEvent> {
            let retained = super::materialization::initial(
                root,
                replication_id,
                bytes.len() as u64,
                report_capacity,
            )?;
            let manifest = artifacts.put(&bytes)?;
            Ok(CampaignEvent::ConfigureScheduled {
                manifest,
                started_ms: now_ms()?,
                evidence_limit: super::materialization::STORE_LIMIT,
                bundle_bytes: retained,
                confirmation_dataset: frozen
                    .files
                    .get("confirmation.json")
                    .map(|r| r.digest.clone()),
            })
        };
        prepare().map_err(|error| std::io::Error::other(error.to_string()).into())
    })?;
    super::runner::fault("after_replication_publication");
    super::run(RunOptions {
        store: root.into(),
        study_id: replication_id.into(),
        allow_trusted_local: allow,
    })
    .await
}
