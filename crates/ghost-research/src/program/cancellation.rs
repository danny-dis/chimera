use super::{control, event, now_ms, status, ProgramResult, MAX_BYTES, SNAPSHOT_BYTES};
#[cfg(test)]
mod adaptive_report_tests;
use crate::adapters::{
    artifact_store::FileArtifactStore,
    file_store::{CampaignGuard, FileStudyStore, StoreError},
};
use crate::campaign::{project, CampaignEvent};
use crate::ports::ArtifactStore;
use crate::state::{StudySnapshot, StudyStatus};
use serde_json::{json, Value};
use std::path::Path;

pub(super) fn request(root: &Path, id: &str) -> ProgramResult<Value> {
    let store = FileStudyStore::open(root, SNAPSHOT_BYTES)?;
    let snapshot = control::retry(
        || {
            let snapshot = store.load(id)?;
            store.request_cancel(id, snapshot.revision())
        },
        true,
    )?;
    pause_after_request(root, id)?;
    if snapshot.status() == StudyStatus::Created && project(&snapshot)?.cancel_requested {
        match store.try_own(id) {
            Ok(owner) => {
                finish(root, id, &store, &owner, None)?;
            }
            Err(StoreError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => (),
            Err(StoreError::UnresolvedCampaign(_) | StoreError::Terminal) => (),
            Err(error) => return Err(error.into()),
        }
    }
    status(root, id)
}
fn pause_after_request(root: &Path, id: &str) -> ProgramResult<()> {
    if std::env::var("GHOST_RESEARCH_TEST_PAUSE_AFTER_CANCEL_REQUEST").as_deref() != Ok(id) {
        return Ok(());
    }
    super::bundle::write_new(&root.join(format!(".cancel-{id}-request-ready")), b"ready")?;
    let start = std::time::Instant::now();
    while !root.join(format!(".cancel-{id}-request-release")).is_file() {
        if start.elapsed() >= std::time::Duration::from_secs(20) {
            return Err("cancellation test barrier exceeded deadline".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    Ok(())
}
fn report(snapshot: &StudySnapshot) -> ProgramResult<Value> {
    let ledger = project(snapshot)?;
    let trials = ledger.attempts.iter().map(|(id, a)| json!({"trial_id":id,"purpose":a.purpose,"observed":a.observed,"successful":a.successful,"unknown_effect":a.unknown_effect,"artifacts":a.artifacts})).collect::<Vec<_>>();
    let mut value = json!({"schema_version":1,"study_id":snapshot.plan().study_id,"status":"cancelled","claim_scope":snapshot.plan().claim_scope,"finding":{"decision":"defer","adoption_eligible":false,"reasons":["cancelled"]},"trials":trials,"unknown_effect":ledger.attempts.values().any(|a| !a.observed || a.unknown_effect),"reserved_bytes":ledger.reserved_bytes(),"automatic_replay":false,"evidence_preserved":true});
    annotate_adaptive(&mut value, &ledger);
    Ok(value)
}
fn annotate_adaptive(value: &mut Value, ledger: &crate::campaign::CampaignProjection) {
    if let Some(metadata) = ledger.adaptive_report() {
        value["adaptive"] = metadata;
        value["controller_model_calls"] = Value::Null;
    }
}
pub(super) fn finish(
    root: &Path,
    id: &str,
    store: &FileStudyStore,
    owner: &CampaignGuard,
    normal: Option<&Value>,
) -> ProgramResult<Value> {
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
    let mut returned = None;
    control::retry(
        || {
            let snapshot = store.load(id)?;
            let ledger = project(&snapshot)?;
            if ledger.cancel_requested {
                for (attempt_id, attempt) in &ledger.attempts {
                    if !attempt.launched && !attempt.observed {
                        let diagnostic = artifacts
                            .put(br#"{"cancelled_before_launch":true,"process_started":false}"#)?;
                        store.apply(
                            owner,
                            snapshot.revision(),
                            event(CampaignEvent::Observed {
                                attempt_id: attempt_id.clone(),
                                successful: false,
                                unknown_effect: false,
                                now_ms: now_ms()
                                    .map_err(|e| std::io::Error::other(e.to_string()))?,
                                elapsed_ms: 0,
                                artifacts: vec![diagnostic],
                            }),
                        )?;
                        return Err(StoreError::Conflict {
                            expected: snapshot.revision(),
                            actual: snapshot.revision() + 1,
                        });
                    }
                }
            }
            let mut value = if ledger.cancel_requested {
                report(&snapshot).map_err(|e| std::io::Error::other(e.to_string()))?
            } else {
                normal.cloned().ok_or_else(|| {
                    std::io::Error::other("no normal outcome or cancellation intent")
                })?
            };
            if let Some(parent) = normal
                .and_then(|report| report.get("parent_study"))
                .and_then(Value::as_str)
            {
                value["parent_study"] = parent.into();
                value["original_finding_mutated"] = false.into();
            }
            annotate_adaptive(&mut value, &ledger);
            super::harness::annotate(root, &snapshot, &mut value);
            let limit = snapshot
                .plan()
                .budgets
                .max_output_bytes
                .min(MAX_BYTES as u64) as usize;
            let mut bytes = serde_json::to_vec(&value).map_err(crate::ResearchError::from)?;
            if bytes.len() > limit {
                value = json!({"schema_version":1,"study_id":id,"status":if ledger.cancel_requested {"cancelled"} else {"failed"},"finding":{"decision":"defer","adoption_eligible":false},"unknown_effect":ledger.attempts.values().any(|a| !a.observed || a.unknown_effect),"evidence_preserved":true,"detail":"bounded report; full attempt evidence remains in authoritative snapshot"});
                annotate_adaptive(&mut value, &ledger);
                super::harness::annotate(root, &snapshot, &mut value);
                bytes = serde_json::to_vec(&value).map_err(crate::ResearchError::from)?;
            }
            if bytes.len() > limit {
                return Err(std::io::Error::other(
                    "bounded final report exceeds plan output limit",
                )
                .into());
            }
            let reference = artifacts.put(&bytes)?;
            super::runner::fault("before_finding");
            store.conclude(
                owner,
                snapshot.revision(),
                reference,
                ledger.cancel_requested,
            )?;
            returned = Some(value);
            Ok(())
        },
        true,
    )?;
    super::runner::fault("after_finding");
    returned.ok_or_else(|| "final report was not persisted".into())
}
