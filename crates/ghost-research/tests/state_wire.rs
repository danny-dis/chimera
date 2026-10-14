mod support;

use ghost_research::contracts::Phase;
use ghost_research::state::{StudyEvent, StudySnapshot, StudyStatus};
use serde_json::json;
use support::*;

#[test]
fn snapshot_deserialization_rejects_corrupted_history_schema_and_projection() {
    let wire = serde_json::to_value(completed_baseline()).unwrap();
    for field in ["status", "revision", "unknown"] {
        let mut bad = wire.clone();
        bad[field] = json!(1);
        assert!(serde_json::from_value::<StudySnapshot>(bad).is_err());
    }
    for version in [0, 2] {
        let mut bad = wire.clone();
        bad["schema_version"] = json!(version);
        assert!(serde_json::from_value::<StudySnapshot>(bad).is_err());
    }
    for events in [
        json!(["finish"]),
        json!(["begin", "begin"]),
        json!(["cancel", "begin"]),
        json!(["begin", {"launched":{"attempt_id":"baseline-1"}}]),
    ] {
        let mut bad = wire.clone();
        bad["events"] = events;
        assert!(serde_json::from_value::<StudySnapshot>(bad).is_err());
    }
    let mut bad = wire;
    bad["events"][3]["recorded"]["receipt"]["candidate_id"] = json!("wrong");
    assert!(serde_json::from_value::<StudySnapshot>(bad).is_err());
}

#[test]
fn events_deny_unknown_fields() {
    for event in [
        json!({"prepare":{"attempt_id":"a","candidate_id":"c","candidate_digest":plan().baseline_digest,"phase":"baseline","extra":true}}),
        json!({"launched":{"attempt_id":"a","extra":true}}),
        json!({"interrupted":{"attempt_id":"a","extra":true}}),
        json!({"recorded":{"receipt":receipt(&baseline_prepare()),"extra":true}}),
        json!({"begin":{},"cancel":null}),
    ] {
        assert!(serde_json::from_value::<StudyEvent>(event).is_err());
    }
}

#[test]
fn construction_revalidates_directly_mutated_plan() {
    let mut bad = plan();
    bad.budgets.max_trials = 0;
    assert!(StudySnapshot::new(bad).is_err());
    let mut bad = plan();
    bad.candidate_search_space.candidates[0].chunk_bytes = 0;
    assert!(StudySnapshot::new(bad).is_err());
}

#[test]
fn history_cap_reserves_the_final_slot_for_cancellation() {
    let mut p = plan();
    p.budgets.max_trials = 3_000;
    let mut events = vec![StudyEvent::Begin];
    for index in 0..2_047 {
        let id = format!("attempt-{index}");
        events.push(prepare(
            &id,
            "baseline",
            p.baseline_digest.clone(),
            Phase::Baseline,
        ));
        events.push(interrupt(&id));
    }
    let wire = json!({"schema_version":1,"plan":p,"events":events});
    let snapshot: StudySnapshot = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(snapshot.revision(), 4_095);
    assert!(snapshot.apply(baseline_prepare()).is_err());
    let full = snapshot.apply(StudyEvent::Cancel).unwrap();
    assert_eq!(full.revision(), 4_096);
    assert_eq!(full.status(), StudyStatus::Cancelled);
    assert!(full.apply(StudyEvent::Cancel).is_err());
    let full_wire = serde_json::to_value(&full).unwrap();
    assert_eq!(
        serde_json::from_value::<StudySnapshot>(full_wire).unwrap(),
        full
    );
    let mut overflow = wire;
    overflow["events"].as_array_mut().unwrap().extend([
        serde_json::to_value(baseline_prepare()).unwrap(),
        json!("cancel"),
    ]);
    assert!(serde_json::from_value::<StudySnapshot>(overflow).is_err());
}
