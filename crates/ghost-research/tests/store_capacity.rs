mod support;

use ghost_research::adapters::file_store::{FileStudyStore, StoreError};
use ghost_research::contracts::Phase;
use ghost_research::state::{StudyEvent, StudySnapshot, StudyStatus};
use ghost_research::ResearchError;
use serde_json::json;

#[test]
fn persisted_4095_event_history_can_cancel_at_exact_byte_limit_and_reopen() {
    let mut plan = support::plan();
    plan.budgets.max_trials = 3_000;
    let id = plan.study_id.clone();
    let mut events = vec![StudyEvent::Begin];
    for index in 0..2_047 {
        let attempt = format!("attempt-{index}");
        events.push(support::prepare(
            &attempt,
            "baseline",
            plan.baseline_digest.clone(),
            Phase::Baseline,
        ));
        events.push(support::interrupt(&attempt));
    }
    // Validate a single replay, rather than persisting and syncing thousands of revisions.
    let snapshot: StudySnapshot = serde_json::from_value(json!({
        "schema_version": 1,
        "plan": plan,
        "events": events,
    }))
    .unwrap();
    assert_eq!(snapshot.revision(), 4_095);
    assert_eq!(snapshot.events().len(), 4_095);
    assert_eq!(snapshot.status(), StudyStatus::Running);
    let cancelled = snapshot.apply(StudyEvent::Cancel).unwrap();
    let old_bytes = serde_json::to_vec(&snapshot).unwrap();
    let cancelled_bytes = serde_json::to_vec(&cancelled).unwrap();
    let limit = cancelled_bytes.len();
    assert!(old_bytes.len() < limit - 1);

    let root = tempfile::tempdir().unwrap();
    let record = root.path().join(format!("{id}.json"));
    let orphan = root.path().join(format!(".{id}.foreign.tmp"));
    let foreign_bytes = b"unpublished capacity-boundary evidence\0\xff";
    std::fs::write(&record, &old_bytes).unwrap();
    std::fs::write(&orphan, foreign_bytes).unwrap();

    let narrower = FileStudyStore::open(root.path(), limit - 1).unwrap();
    for error in [
        narrower.load(&id).unwrap_err(),
        narrower.cancel(&id, 4_095).unwrap_err(),
    ] {
        match error {
            StoreError::Io(error) => {
                assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
                assert_eq!(
                    error.to_string(),
                    "snapshot limit must leave room for cancellation"
                );
            }
            other => panic!("expected cancellation-reserve rejection, got {other:?}"),
        }
    }
    assert_eq!(std::fs::read(&record).unwrap(), old_bytes);
    assert_eq!(std::fs::read(&orphan).unwrap(), foreign_bytes);
    drop(narrower);

    let store = FileStudyStore::open(root.path(), limit).unwrap();
    assert_eq!(store.load(&id).unwrap(), snapshot);
    let owner = store.try_own(&id).unwrap();
    match store.apply(&owner, 4_095, support::baseline_prepare()) {
        Err(StoreError::Contract(ResearchError::Validation(message))) => {
            assert_eq!(
                message,
                "study event limit reserves the final slot for termination"
            );
        }
        other => panic!("expected final-slot reservation rejection, got {other:?}"),
    }
    assert_eq!(std::fs::read(&record).unwrap(), old_bytes);
    assert_eq!(store.load(&id).unwrap(), snapshot);

    let terminal = store.cancel(&id, 4_095).unwrap();
    assert_eq!(terminal, cancelled);
    assert_eq!(terminal.revision(), 4_096);
    assert_eq!(terminal.events().len(), 4_096);
    assert_eq!(&terminal.events()[..4_095], snapshot.events());
    assert_eq!(terminal.events().last(), Some(&StudyEvent::Cancel));
    assert_eq!(terminal.status(), StudyStatus::Cancelled);
    let persisted = std::fs::read(&record).unwrap();
    assert_eq!(persisted.len(), limit);
    assert_eq!(persisted, cancelled_bytes);
    drop(owner);
    drop(store);

    let reopened = FileStudyStore::open(root.path(), limit).unwrap();
    assert_eq!(reopened.load(&id).unwrap(), terminal);
    assert!(matches!(reopened.try_own(&id), Err(StoreError::Terminal)));
    assert!(matches!(
        reopened.cancel(&id, 4_096),
        Err(StoreError::Contract(ResearchError::Validation(_)))
    ));
    assert_eq!(std::fs::read(&record).unwrap(), cancelled_bytes);
    assert_eq!(std::fs::read(&orphan).unwrap(), foreign_bytes);
}
