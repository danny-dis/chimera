//! Whole-store regular-file payload inventory for cooperative registered workloads.
//! This is not an OS filesystem-block quota or a malicious-writer sandbox.
use super::{bundle, ProgramResult, MAX_BYTES};
use crate::campaign::disk::{METADATA_CAPACITY, TRIAL_CAPACITY};
use serde::Serialize;
use std::path::Path;

pub const STORE_LIMIT: u64 = 1024 * MAX_BYTES as u64;
#[derive(Debug, Serialize)]
pub struct Inventory {
    pub payload_bytes: u64,
    pub files: u64,
}
pub fn inventory(root: &Path) -> ProgramResult<Inventory> {
    bundle::validate_path(root)?;
    let mut pending = vec![(root.to_path_buf(), 0usize)];
    let mut count = 0usize;
    let mut result = Inventory {
        payload_bytes: 0,
        files: 0,
    };
    while let Some((directory, depth)) = pending.pop() {
        if depth > 32 {
            return Err("store inventory exceeds depth bound".into());
        }
        for entry in std::fs::read_dir(directory)? {
            let entry = entry?;
            count += 1;
            if count > 65536 {
                return Err("store inventory exceeds entry bound".into());
            }
            let path = entry.path();
            bundle::validate_path(&path)?;
            let metadata = std::fs::symlink_metadata(&path)?;
            if metadata.is_dir() {
                pending.push((path, depth + 1));
            } else if metadata.is_file() {
                result.payload_bytes = result
                    .payload_bytes
                    .checked_add(metadata.len())
                    .ok_or("store inventory overflow")?;
                result.files += 1;
            } else {
                return Err("store inventory contains nonregular member".into());
            }
        }
    }
    Ok(result)
}
/// Called only while the store's existing lifetime ownership lock is held.
/// The immutable journal precedes content writes and survives failed publication.
pub(super) fn initial(root: &Path, id: &str, extra: u64, report: u64) -> ProgramResult<u64> {
    ghost_storage::RecordKey::parse(id)?;
    let before = inventory(root)?.payload_bytes;
    let retained = before
        .checked_add(extra)
        .ok_or("initial materialization overflow")?;
    if extra > 17 * MAX_BYTES as u64
        || retained
            .checked_add(METADATA_CAPACITY)
            .and_then(|n| n.checked_add(report))
            .is_none_or(|n| n > STORE_LIMIT)
    {
        return Err("initial whole-store materialization exceeds budget".into());
    }
    let directory = root.join(".materialization");
    bundle::validate_path(&directory)?;
    std::fs::create_dir_all(&directory)?;
    bundle::write_new(
        &directory.join(format!("{id}.json")),
        &serde_json::to_vec(
            &serde_json::json!({"schema_version":1,"study_id":id,"initial_store_payload_bytes":before,"new_payload_capacity":extra,"metadata_capacity":METADATA_CAPACITY,"report_capacity":report,"limit":STORE_LIMIT,"scope":"regular-file payload; cooperative registered workload; not an OS quota"}),
        )?,
    )?;
    super::runner::fault("after_initial_materialization_admission");
    Ok(retained)
}
pub(super) fn before_trial(root: &Path, limit: u64) -> ProgramResult<()> {
    let actual = inventory(root)?.payload_bytes;
    if actual
        .checked_add(TRIAL_CAPACITY)
        .and_then(|n| n.checked_add(METADATA_CAPACITY))
        .and_then(|n| n.checked_add(MAX_BYTES as u64))
        .is_none_or(|n| n > limit)
    {
        return Err("whole-store disk headroom cannot admit another trial".into());
    }
    Ok(())
}
pub(super) fn verify(root: &Path, retained: u64) -> ProgramResult<()> {
    if inventory(root)?.payload_bytes > retained {
        return Err("controlled store payload exceeds retained materialization reservation".into());
    }
    Ok(())
}
