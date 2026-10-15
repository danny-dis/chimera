mod support;

use ghost_research::campaign::{self, CampaignEvent, CampaignProjection};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;
use ghost_research::state::{StudyEvent, StudySnapshot, StudyStatus};
use serde_json::{json, Value};

fn reference(bytes: &[u8]) -> ArtifactRef {
    ArtifactRef {
        digest: artifact_digest(bytes),
        byte_len: bytes.len() as u64,
    }
}

fn wire(value: Value) -> CampaignEvent {
    serde_json::from_value(value).expect("campaign event must deserialize at runtime")
}

fn event(value: Value) -> StudyEvent {
    serde_json::from_value(json!({"campaign": {"event": value}})).unwrap()
}

fn configure(kind: &str) -> Value {
    json!({
        "kind": kind, "manifest": reference(b"manifest"), "started_ms": 100,
        "evidence_limit": 100_000, "bundle_bytes": 8
    })
}

fn request() -> Value {
    json!({"kind": "cancel_requested"})
}

fn reserve() -> Value {
    json!({
        "kind": "reserve", "attempt_id": "baseline",
        "candidate_digest": support::plan().baseline_digest,
        "purpose": "baseline", "now_ms": 101, "bytes": 4096
    })
}

fn launch() -> Value {
    json!({
        "kind": "launch_intent", "attempt_id": "baseline",
        "nonce": "frozen-nonce", "now_ms": 102
    })
}

fn observed(successful: bool, unknown_effect: bool) -> Value {
    json!({
        "kind": "observed", "attempt_id": "baseline", "successful": successful,
        "unknown_effect": unknown_effect, "now_ms": 103, "elapsed_ms": 1,
        "artifacts": [reference(b"actual cleanup evidence")]
    })
}

fn conclude() -> Value {
    json!({"kind": "conclude", "report": reference(b"cancelled report")})
}

fn configured(kind: &str) -> StudySnapshot {
    StudySnapshot::new(support::plan())
        .unwrap()
        .apply(event(configure(kind)))
        .unwrap()
}

fn running() -> StudySnapshot {
    configured("configure_budgeted")
        .apply(StudyEvent::Begin)
        .unwrap()
}

fn reserved(launched: bool) -> StudySnapshot {
    let snapshot = running().apply(event(reserve())).unwrap();
    if launched {
        snapshot.apply(event(launch())).unwrap()
    } else {
        snapshot
    }
}

fn replay(snapshot: &StudySnapshot) -> StudySnapshot {
    serde_json::from_slice(&serde_json::to_vec(snapshot).unwrap()).unwrap()
}

#[test]
fn cancellation_request_wire_has_no_fields_and_requires_configuration() {
    let request = wire(request());
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({"kind": "cancel_requested"})
    );
    assert!(serde_json::from_value::<CampaignEvent>(json!({
        "kind": "cancel_requested", "reason": "extra field"
    }))
    .is_err());
    assert!(CampaignProjection::default()
        .apply(&support::plan(), &request)
        .is_err());
    assert!(StudySnapshot::new(support::plan())
        .unwrap()
        .apply(StudyEvent::Campaign { event: request })
        .is_err());
}

#[test]
fn created_request_blocks_begin_without_starting_execution() {
    for kind in ["configure", "configure_budgeted"] {
        let snapshot = configured(kind).apply(event(request())).unwrap();
        assert_eq!(snapshot.status(), StudyStatus::Created);
        assert!(snapshot.apply(StudyEvent::Begin).is_err());
        assert!(snapshot.apply(event(reserve())).is_err());
        assert_eq!(replay(&snapshot), snapshot);
    }
}

#[test]
fn running_request_blocks_a_valid_new_reservation() {
    let snapshot = reserved(true)
        .apply(event(observed(true, false)))
        .unwrap()
        .apply(event(request()))
        .unwrap();
    let next = json!({
        "kind": "reserve", "attempt_id": "reproduction",
        "candidate_digest": support::plan().baseline_digest,
        "purpose": "reproduction", "now_ms": 104, "bytes": 4096
    });
    let mut ledger = campaign::project(&snapshot).unwrap();
    let before = ledger.reserved_bytes();
    assert!(ledger.apply(snapshot.plan(), &wire(next.clone())).is_err());
    assert_eq!(ledger.reserved_bytes(), before);
    assert_eq!(ledger.attempts.len(), 1);
    assert!(snapshot.apply(event(next)).is_err());
    assert_eq!(snapshot.status(), StudyStatus::Running);
}

#[test]
fn running_request_blocks_launch_of_an_existing_reservation() {
    let snapshot = reserved(false).apply(event(request())).unwrap();
    let mut ledger = campaign::project(&snapshot).unwrap();
    assert!(ledger.apply(snapshot.plan(), &wire(launch())).is_err());
    assert!(!ledger.attempts["baseline"].launched);
    assert!(snapshot.apply(event(launch())).is_err());
}

#[test]
fn requested_cleanup_cannot_be_admitted_as_success() {
    let snapshot = reserved(true).apply(event(request())).unwrap();
    let mut ledger = campaign::project(&snapshot).unwrap();
    assert!(ledger
        .apply(snapshot.plan(), &wire(observed(true, false)))
        .is_err());
    assert!(!ledger.attempts["baseline"].observed);
    assert!(snapshot.apply(event(observed(true, false))).is_err());
}

#[test]
fn failed_cleanup_preserves_actual_evidence_before_conclude_and_terminal_cancel() {
    for unknown_effect in [false, true] {
        let snapshot = reserved(true)
            .apply(event(request()))
            .unwrap()
            .apply(event(observed(false, unknown_effect)))
            .unwrap();
        let ledger = campaign::project(&snapshot).unwrap();
        let attempt = &ledger.attempts["baseline"];
        assert!(attempt.launched && attempt.observed);
        assert!(!attempt.successful);
        assert_eq!(attempt.unknown_effect, unknown_effect);
        assert_eq!(
            attempt.artifacts,
            vec![reference(b"actual cleanup evidence")]
        );
        let concluded = snapshot.apply(event(conclude())).unwrap();
        assert_eq!(concluded.status(), StudyStatus::Running);
        let cancelled = concluded.apply(StudyEvent::Cancel).unwrap();
        assert_eq!(cancelled.status(), StudyStatus::Cancelled);
        assert_eq!(replay(&cancelled), cancelled);
        let ledger = campaign::project(&cancelled).unwrap();
        assert_eq!(ledger.report, Some(reference(b"cancelled report")));
        assert_eq!(ledger.attempts["baseline"].unknown_effect, unknown_effect);
        assert_eq!(ledger.attempts["baseline"].artifacts, attempt.artifacts);
        for forbidden in [
            event(request()),
            event(conclude()),
            event(observed(false, false)),
            event(reserve()),
            event(launch()),
            StudyEvent::Begin,
            StudyEvent::Cancel,
        ] {
            assert!(cancelled.apply(forbidden).is_err());
        }
    }
}

#[test]
fn created_requested_campaign_can_conclude_before_terminal_cancel() {
    for kind in ["configure", "configure_budgeted"] {
        let snapshot = configured(kind).apply(event(request())).unwrap();
        let concluded = snapshot.apply(event(conclude())).unwrap();
        assert_eq!(concluded.status(), StudyStatus::Created);
        assert!(concluded.apply(StudyEvent::Begin).is_err());
        let cancelled = concluded.apply(StudyEvent::Cancel).unwrap();
        assert_eq!(cancelled.status(), StudyStatus::Cancelled);
        assert_eq!(replay(&cancelled), cancelled);
        assert!(campaign::project(&cancelled).unwrap().attempts.is_empty());
        assert!(cancelled.apply(event(request())).is_err());
    }
}

#[test]
fn requested_unlaunched_reservation_accepts_only_failed_cleanup() {
    for unknown_effect in [false, true] {
        let reserved = reserved(false);
        assert!(reserved
            .apply(event(observed(false, unknown_effect)))
            .is_err());
        let requested = reserved.apply(event(request())).unwrap();
        assert!(requested.apply(event(observed(true, false))).is_err());
        let cleaned = requested
            .apply(event(observed(false, unknown_effect)))
            .unwrap();
        let ledger = campaign::project(&cleaned).unwrap();
        let attempt = &ledger.attempts["baseline"];
        assert!(!attempt.launched);
        assert!(attempt.observed);
        assert!(!attempt.successful);
        assert_eq!(attempt.unknown_effect, unknown_effect);
        assert_eq!(
            attempt.artifacts,
            vec![reference(b"actual cleanup evidence")]
        );
        assert!(cleaned
            .apply(event(observed(false, unknown_effect)))
            .is_err());
        let cancelled = cleaned
            .apply(event(conclude()))
            .unwrap()
            .apply(StudyEvent::Cancel)
            .unwrap();
        assert_eq!(cancelled.status(), StudyStatus::Cancelled);
        assert_eq!(replay(&cancelled), cancelled);
    }
}

#[test]
fn requested_cleanup_still_requires_nonempty_artifacts() {
    for launched in [false, true] {
        let snapshot = reserved(launched).apply(event(request())).unwrap();
        let mut empty = observed(false, false);
        empty["artifacts"] = json!([]);
        assert!(snapshot.apply(event(empty)).is_err());
        assert!(!campaign::project(&snapshot).unwrap().attempts["baseline"].observed);
    }
}

#[test]
fn ordinary_conclusion_and_legacy_terminal_cancel_remain_immutable() {
    for kind in ["configure", "configure_budgeted"] {
        let created = configured(kind);
        assert!(created.apply(event(conclude())).is_err());
        let completed = created
            .apply(StudyEvent::Begin)
            .unwrap()
            .apply(event(conclude()))
            .unwrap();
        assert_eq!(completed.status(), StudyStatus::Completed);
        assert!(completed.apply(StudyEvent::Cancel).is_err());
        assert!(completed.apply(event(request())).is_err());
        let mut ledger = campaign::project(&completed).unwrap();
        assert!(ledger.apply(completed.plan(), &wire(request())).is_err());
    }
    let cancelled = StudySnapshot::new(support::plan())
        .unwrap()
        .apply(StudyEvent::Cancel)
        .unwrap();
    assert_eq!(cancelled.status(), StudyStatus::Cancelled);
    assert!(cancelled.apply(StudyEvent::Begin).is_err());
    assert!(cancelled.apply(event(configure("configure"))).is_err());
    assert!(cancelled.apply(event(request())).is_err());
}
