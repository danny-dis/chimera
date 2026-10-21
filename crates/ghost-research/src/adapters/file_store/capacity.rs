use super::*;
use crate::campaign::{project, CampaignEvent};
use crate::state::MAX_EVENTS;

const METADATA_BYTES: usize = 8192;
pub(super) fn admit(snapshot: &StudySnapshot, max_bytes: usize) -> Result<()> {
    if !matches!(
        snapshot.status(),
        StudyStatus::Created | StudyStatus::Running
    ) {
        return Ok(());
    }
    let ledger = project(snapshot)?;
    if ledger.report_capacity == 0 {
        return Ok(());
    }
    let mut prefix = snapshot.clone();
    if ledger.cancel_requested {
        let index = snapshot
            .events()
            .iter()
            .position(|e| {
                matches!(
                    e,
                    StudyEvent::Campaign {
                        event: CampaignEvent::CancelRequested {}
                    }
                )
            })
            .ok_or_else(|| std::io::Error::other("missing cancellation prefix"))?;
        let mut wire = serde_json::to_value(snapshot).map_err(ResearchError::from)?;
        wire["events"]
            .as_array_mut()
            .expect("snapshot event array")
            .truncate(index);
        prefix = serde_json::from_value(wire).map_err(ResearchError::from)?;
    }
    let pending = project(&prefix)?.attempts.values().any(|a| !a.observed);
    let events = prefix.events().len() + 3 + usize::from(pending);
    let bytes = serde_json::to_vec(&prefix)
        .map_err(ResearchError::from)?
        .len();
    if events > MAX_EVENTS
        || bytes
            .checked_add(METADATA_BYTES)
            .is_none_or(|n| n > max_bytes)
    {
        return Err(ResearchError::Validation(
            "snapshot must reserve full cancellation metadata and event suffix".into(),
        )
        .into());
    }
    Ok(())
}
