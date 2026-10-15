use super::*;
use crate::campaign::{project, CampaignEvent};
use crate::evidence::ArtifactRef;

impl FileStudyStore {
    pub fn request_cancel(&self, id: &str, expected: u64) -> Result<StudySnapshot> {
        let key = RecordKey::parse(id)?;
        let _lock = self.record_lock(&key)?;
        let current = self.read(&key)?;
        if current.revision() != expected {
            return Err(StoreError::Conflict {
                expected,
                actual: current.revision(),
            });
        }
        if matches!(
            current.status(),
            StudyStatus::Cancelled | StudyStatus::Completed | StudyStatus::Deferred
        ) {
            return Ok(current);
        }
        let ledger = project(&current)?;
        if ledger.cancel_requested {
            return Ok(current);
        }
        let event = if ledger.report_capacity > 0 {
            StudyEvent::Campaign {
                event: CampaignEvent::CancelRequested {},
            }
        } else {
            StudyEvent::Cancel
        };
        let next = current.apply(event)?;
        self.publish(&key, &next)?;
        Ok(next)
    }
    pub fn conclude(
        &self,
        owner: &CampaignGuard,
        expected: u64,
        report: ArtifactRef,
        cancelled: bool,
    ) -> Result<StudySnapshot> {
        if owner.root != self.root {
            return Err(StoreError::OwnershipMismatch);
        }
        let _lock = self.record_lock(&owner.key)?;
        let current = self.read(&owner.key)?;
        if current.revision() != expected || project(&current)?.cancel_requested != cancelled {
            return Err(StoreError::Conflict {
                expected,
                actual: current.revision(),
            });
        }
        let mut next = current.apply(StudyEvent::Campaign {
            event: CampaignEvent::Conclude { report },
        })?;
        if cancelled {
            next = next.apply(StudyEvent::Cancel)?;
        }
        self.publish(&owner.key, &next)?;
        Ok(next)
    }
    pub fn cancellation_requested(&self, id: &str) -> Result<bool> {
        let snapshot = self.load(id)?;
        Ok(snapshot.status() == StudyStatus::Cancelled || project(&snapshot)?.cancel_requested)
    }
    pub fn dispatch_guard(&self, id: &str) -> Result<StableLock> {
        let key = RecordKey::parse(id)?;
        let lock = self.record_lock(&key)?;
        let snapshot = self.read(&key)?;
        let ledger = project(&snapshot)?;
        if matches!(
            snapshot.status(),
            StudyStatus::Cancelled | StudyStatus::Completed | StudyStatus::Deferred
        ) || ledger.cancel_requested
            || ledger.report.is_some()
        {
            return Err(ResearchError::Validation(
                "dispatch refused after cancellation or conclusion".into(),
            )
            .into());
        }
        Ok(lock)
    }
}
