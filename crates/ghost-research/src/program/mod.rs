pub mod bundle;
mod cancellation;
mod confirmation;
mod context;
mod control;
mod execution;
pub mod harness;
mod input;
pub mod materialization;
pub mod proposal_wire;
mod proposer;
mod proposer_process;
mod reproduction;
mod runner;
use crate::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use crate::campaign::{project, CampaignEvent};
use crate::ports::ArtifactStore;
use crate::state::{StudyEvent, StudyStatus};
pub use reproduction::reproduce;
pub use runner::{run, RunOptions};
use std::path::Path;
pub type ProgramResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const SNAPSHOT_BYTES: usize = 16 * 1024 * 1024;
pub fn now_ms() -> ProgramResult<u64> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis()
        .try_into()?)
}
pub fn status(root: &Path, id: &str) -> ProgramResult<serde_json::Value> {
    let store = FileStudyStore::open(root, SNAPSHOT_BYTES)?;
    let snapshot = control::retry(|| store.load(id), false)?;
    let ledger = project(&snapshot)?;
    let unresolved = ledger
        .attempts
        .iter()
        .filter(|(_, a)| !a.observed || a.unknown_effect)
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    let state = if ledger.cancel_requested && snapshot.status() != StudyStatus::Cancelled {
        "cancelling".into()
    } else if snapshot.status() != StudyStatus::Cancelled && !unresolved.is_empty() {
        "blocked_unknown_effect".into()
    } else {
        format!("{:?}", snapshot.status()).to_lowercase()
    };
    let report = if let Some(reference) = &ledger.report {
        let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
        Some(crate::parse_strict::<serde_json::Value>(
            &artifacts.read(reference)?,
            MAX_BYTES,
        )?)
    } else {
        None
    };
    let disk = if ledger.schedule_required {
        Some(
            serde_json::json!({"version":1,"store_inventory":materialization::inventory(root)?,"retained_reservation_bytes":ledger.reserved_bytes(),"scope":"whole-store regular-file payload; cooperative registered workload; not filesystem allocation or a hostile-writer quota"}),
        )
    } else {
        None
    };
    Ok(
        serde_json::json!({"study_id":id,"status":state,"revision":snapshot.revision(),"attempts":ledger.attempts.len(),"reserved_bytes":ledger.reserved_bytes(),"report_capacity_bytes":ledger.report_capacity,"cancel_requested":ledger.cancel_requested,"unresolved_attempts":unresolved,"report":report,"snapshot":snapshot,"frozen_schedule":ledger.schedule,"disk_accounting":disk}),
    )
}
pub fn cancel(root: &Path, id: &str) -> ProgramResult<serde_json::Value> {
    cancellation::request(root, id)
}
pub fn export(root: &Path, id: &str, output: &Path) -> ProgramResult<serde_json::Value> {
    let value = status(root, id)?;
    let report = value["report"]
        .as_object()
        .ok_or("study has no terminal report")?;
    if value["disk_accounting"].is_object() {
        let parent = output
            .parent()
            .ok_or("export requires an existing parent")?
            .canonicalize()?;
        if parent.starts_with(root.canonicalize()?) {
            return Err("managed exports must be outside the accounted store root".into());
        }
    }
    let json = serde_json::to_vec_pretty(report)?;
    if json.len() > MAX_BYTES {
        return Err("export exceeds bounded destination budget".into());
    }
    bundle::validate_path(output)?;
    std::fs::create_dir(output)?;
    let text=format!("# Ghost Research finding\n\nStudy: `{id}`\n\nDecision: {}\n\nScope: {}\n\nAdoption eligible: {}\n\nThis export excludes restricted raw output. Process supervision is not a hostile-code sandbox. See report.json for identities, trials, evidence references and limitations.\n",report.get("finding").and_then(|v|v.get("decision")).unwrap_or(&serde_json::Value::Null),report.get("claim_scope").unwrap_or(&serde_json::Value::Null),report.get("finding").and_then(|v|v.get("adoption_eligible")).unwrap_or(&serde_json::Value::Null));
    bundle::write_new(&output.join("report.json"), &json)?;
    bundle::write_new(&output.join("report.md"), text.as_bytes())?;
    Ok(
        serde_json::json!({"exported":true,"study_id":id,"output":output,"raw_artifacts_included":false}),
    )
}
pub(crate) fn event(value: CampaignEvent) -> StudyEvent {
    StudyEvent::Campaign { event: value }
}
