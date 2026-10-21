//! Controller-only exposure checks; protected identities never enter advice.
use super::{Frozen, ProgramResult};
use crate::adapters::artifact_store::FileArtifactStore;
use crate::confirmation_registry::SplitIdentity;
use crate::ports::ArtifactStore;
use crate::program::{bundle::Bundle, confirmation::split, MAX_BYTES};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn overlap(left: &SplitIdentity, right: &SplitIdentity) -> bool {
    left.split_digest == right.split_digest
        || left
            .source_digests
            .iter()
            .any(|v| right.source_digests.contains(v))
        || left
            .task_families
            .iter()
            .any(|v| right.task_families.contains(v))
        || left.case_ids.iter().any(|v| right.case_ids.contains(v))
}

pub(crate) fn protect_capture(
    root: &Path,
    frozen: &[u8],
    captured: &BTreeMap<String, Vec<u8>>,
) -> ProgramResult<()> {
    let Some(hidden) = captured.get("confirmation.json") else {
        return Ok(());
    };
    let frozen: Frozen = crate::parse_strict(frozen, 65_536)?;
    protect(
        root,
        &frozen,
        hidden,
        captured.get("benchmark.json").map(Vec::as_slice),
        captured.get("exploration.json").map(Vec::as_slice),
    )
}

pub(super) fn protect(
    root: &Path,
    frozen: &Frozen,
    hidden: &[u8],
    selection: Option<&[u8]>,
    exploration: Option<&[u8]>,
) -> ProgramResult<()> {
    let hidden = split(hidden)?;
    for bytes in [selection, exploration].into_iter().flatten() {
        if overlap(&split(bytes)?, &hidden) {
            return Err("harness development data overlaps protected confirmation".into());
        }
    }
    if frozen.experience.is_empty() {
        return Ok(());
    }
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
    let mut pending = frozen
        .experience
        .iter()
        .map(|e| e.source_manifest.clone())
        .collect::<Vec<_>>();
    let mut seen = BTreeSet::new();
    while let Some(reference) = pending.pop() {
        if !seen.insert(reference.digest.as_str().to_owned()) {
            continue;
        }
        if seen.len() > 32 {
            return Err("harness experience ancestry exceeds 32 manifests".into());
        }
        let bundle: Bundle = crate::parse_strict(&artifacts.read(&reference)?, MAX_BYTES)?;
        for name in ["benchmark.json", "exploration.json", "confirmation.json"] {
            if let Some(reference) = bundle.files.get(name) {
                if overlap(&split(&artifacts.read(reference)?)?, &hidden) {
                    return Err("harness experience overlaps protected confirmation".into());
                }
            }
        }
        if let Some(reference) = bundle.files.get("harness.json") {
            let inherited: Frozen = crate::parse_strict(&artifacts.read(reference)?, 65_536)?;
            inherited
                .policy
                .validate(inherited.policy.rounds.saturating_mul(3))?;
            if inherited.experience.len() != inherited.policy.experience_studies.len() {
                return Err("inherited experience membership mismatch".into());
            }
            pending.extend(inherited.experience.into_iter().map(|e| e.source_manifest));
        }
    }
    Ok(())
}
