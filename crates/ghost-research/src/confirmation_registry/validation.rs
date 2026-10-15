use std::collections::BTreeSet;

use super::{invalid, types::*, Result};

const MAX_ITEMS: usize = 4096;
pub(super) const MAX_ENTRIES: usize = 128;
pub(super) const MAX_ATTEMPTS: usize = 32;

fn identifier(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(invalid("invalid registry identifier"));
    }
    Ok(())
}

fn unique<T: Ord>(values: &[T]) -> Result<()> {
    if values.is_empty()
        || values.len() > MAX_ITEMS
        || values.iter().collect::<BTreeSet<_>>().len() != values.len()
    {
        return Err(invalid("empty, duplicate or oversized identity set"));
    }
    Ok(())
}

fn overlaps<T: Ord>(left: &[T], right: &[T]) -> bool {
    let left: BTreeSet<_> = left.iter().collect();
    right.iter().any(|item| left.contains(item))
}

fn split_overlap(left: &SplitIdentity, right: &SplitIdentity) -> bool {
    left.split_digest == right.split_digest
        || overlaps(&left.source_digests, &right.source_digests)
        || overlaps(&left.task_families, &right.task_families)
}

impl AdmissionManifest {
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid("unsupported admission version"));
        }
        identifier(&self.provenance.creator)?;
        for split in self.splits() {
            unique(&split.source_digests)?;
            unique(&split.task_families)?;
            unique(&split.case_ids)?;
            for name in split.task_families.iter().chain(&split.case_ids) {
                identifier(name)?;
            }
        }
        let splits = self.splits();
        for (index, left) in splits.iter().enumerate() {
            for right in &splits[index + 1..] {
                if split_overlap(left, right) || overlaps(&left.case_ids, &right.case_ids) {
                    return Err(invalid("admission splits overlap"));
                }
            }
        }
        if self.evidence_kind == EvidenceKind::ConfirmatoryStudy
            && !self.scientific_evidence_eligible()
        {
            return Err(invalid(
                "confirmation provenance does not establish unseen evidence",
            ));
        }
        if self.provenance.known_fixture && self.evidence_kind != EvidenceKind::FixtureConformance {
            return Err(invalid("known fixtures are conformance evidence only"));
        }
        Ok(())
    }
}

impl FrozenSession {
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid("unsupported session version"));
        }
        identifier(&self.study_id)?;
        identifier(&self.campaign_id)?;
        if self.schedule.len() < 3 || self.schedule.len() > MAX_ATTEMPTS {
            return Err(invalid("invalid confirmation schedule length"));
        }
        let mut ids = BTreeSet::new();
        let mut phase = AccessPhase::Confirmation;
        let mut baseline = false;
        let mut finalist = false;
        let mut reconstruction = false;
        for attempt in &self.schedule {
            identifier(&attempt.attempt_id)?;
            if !ids.insert(&attempt.attempt_id) || attempt.phase < phase {
                return Err(invalid("duplicate attempt or regressing phase"));
            }
            phase = attempt.phase;
            match (attempt.phase, attempt.role) {
                (AccessPhase::Confirmation, CandidateRole::Baseline) => baseline = true,
                (AccessPhase::Confirmation, CandidateRole::Finalist) => finalist = true,
                (AccessPhase::Reconstruction, CandidateRole::Finalist) => reconstruction = true,
                _ => (),
            }
            if attempt.phase == AccessPhase::Reconstruction && !(baseline && finalist) {
                return Err(invalid("reconstruction precedes paired confirmation"));
            }
        }
        if !(baseline && finalist && reconstruction) {
            return Err(invalid(
                "schedule lacks paired confirmation and finalist reconstruction",
            ));
        }
        Ok(())
    }
}

pub(super) fn fresh(previous: &RegistryEntry, incoming: &RegistryEntry) -> Result<()> {
    if let (Some(left), Some(right)) = (&previous.session, &incoming.session) {
        if left.campaign_id == right.campaign_id {
            return Err(invalid(
                "campaign already has a frozen confirmation session",
            ));
        }
    }
    let left = &previous.manifest;
    let right = &incoming.manifest;
    if left.bundle_digest == right.bundle_digest
        || left.confirmation.split_digest == right.confirmation.split_digest
        || left
            .splits()
            .iter()
            .any(|split| split_overlap(split, &right.confirmation))
        || right
            .splits()
            .iter()
            .any(|split| split_overlap(split, &left.confirmation))
    {
        return Err(invalid(
            "confirmation data or source family already consumed",
        ));
    }
    Ok(())
}

impl RegistryEntry {
    pub(super) fn validate(&self) -> Result<()> {
        self.manifest.validate()?;
        if !self.consumed || self.manifest.digest()? != self.manifest_digest {
            return Err(invalid("registry admission identity mismatch"));
        }
        let Some(session) = &self.session else {
            if !self.human_exposed
                || !self.exposed
                || self.session_digest.is_some()
                || !self.attempts.is_empty()
                || self.phase.is_some()
            {
                return Err(invalid("invalid inspection record"));
            }
            return Ok(());
        };
        session.validate()?;
        if self.human_exposed
            || self.session_digest.as_ref() != Some(&session.digest()?)
            || session.admission_digest != self.manifest_digest
            || self.attempts.len() != session.schedule.len()
        {
            return Err(invalid("frozen session identity mismatch"));
        }
        let mut expected_phase = None;
        let mut pending_or_blocked = false;
        for (state, scheduled) in self.attempts.iter().zip(&session.schedule) {
            if *state == AttemptState::Pending {
                pending_or_blocked = true;
                continue;
            }
            if pending_or_blocked {
                return Err(invalid("nonmonotonic confirmation attempt history"));
            }
            expected_phase = Some(scheduled.phase);
            if *state != AttemptState::Succeeded {
                pending_or_blocked = true;
            }
        }
        if self.exposed != expected_phase.is_some() || self.phase != expected_phase {
            return Err(invalid("exposure or phase does not match attempt history"));
        }
        Ok(())
    }
}

impl RegistryStatus {
    pub(super) fn validate(&self) -> Result<()> {
        if self.schema_version != 1 || self.entries.len() > MAX_ENTRIES {
            return Err(invalid("invalid registry version or entry count"));
        }
        for (index, entry) in self.entries.iter().enumerate() {
            entry.validate()?;
            for previous in &self.entries[..index] {
                fresh(previous, entry)?;
            }
        }
        Ok(())
    }
}
