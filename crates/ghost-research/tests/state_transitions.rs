mod support;

use ghost_research::contracts::{Measurement, Phase, TrialStatus, UnknownReason};
use ghost_research::identity::artifact_digest;
use ghost_research::state::{StudyEvent, StudySnapshot, StudyStatus};
use support::*;

#[test]
fn lifecycle_is_pure_replayed_and_always_deferred() {
    let initial = StudySnapshot::new(plan()).unwrap();
    assert_eq!(initial.plan(), &plan());
    assert_eq!(initial.revision(), 0);
    assert_eq!(initial.status(), StudyStatus::Created);
    let baseline = completed_baseline();
    let selected = complete(&baseline, selection_prepare("selection-1"));
    let finished = selected.apply(StudyEvent::Finish).unwrap();
    assert!(initial.events().is_empty());
    assert_eq!(finished.status(), StudyStatus::Deferred);
    assert_eq!(finished.revision(), 8);
    finished.validate().unwrap();
    let wire = serde_json::to_value(&finished).unwrap();
    assert_eq!(wire.as_object().unwrap().len(), 3);
    let restored: StudySnapshot = serde_json::from_value(wire).unwrap();
    assert_eq!(restored, finished);
    let mut replay = initial;
    for event in finished.events() {
        replay = replay.apply(event.clone()).unwrap();
    }
    assert_eq!(replay, finished);
}

#[test]
fn rejects_invalid_order_without_changing_source() {
    let initial = StudySnapshot::new(plan()).unwrap();
    for event in [
        baseline_prepare(),
        StudyEvent::Finish,
        launch("baseline-1"),
        interrupt("baseline-1"),
    ] {
        assert!(initial.apply(event).is_err());
    }
    let running = running();
    for event in [
        StudyEvent::Begin,
        StudyEvent::Finish,
        selection_prepare("selection-1"),
        recorded(&baseline_prepare()),
    ] {
        assert!(running.apply(event).is_err());
    }
    let prepared = running.apply(baseline_prepare()).unwrap();
    assert!(prepared.apply(baseline_prepare()).is_err());
    assert!(prepared.apply(recorded(&baseline_prepare())).is_err());
    assert_eq!(running.revision(), 1);
}

#[test]
fn validates_ids_baseline_digest_and_confirmation() {
    for bad in ["", "../bad", "bad id", "-bad", "é", &"a".repeat(65)] {
        assert!(running()
            .apply(prepare(
                bad,
                "baseline",
                plan().baseline_digest,
                Phase::Baseline
            ))
            .is_err());
        assert!(running()
            .apply(prepare(
                "trial-1",
                bad,
                plan().baseline_digest,
                Phase::Baseline
            ))
            .is_err());
    }
    assert!(running()
        .apply(prepare(
            "trial-1",
            "baseline",
            artifact_digest(b"wrong"),
            Phase::Baseline
        ))
        .is_err());
    assert!(running()
        .apply(prepare(
            "trial-1",
            "baseline",
            plan().baseline_digest,
            Phase::Confirmation
        ))
        .is_err());
}

#[test]
fn launch_interrupt_and_receipt_must_match_pending_identity() {
    let event = baseline_prepare();
    let prepared = running().apply(event.clone()).unwrap();
    assert!(prepared.apply(launch("other")).is_err());
    assert!(prepared.apply(interrupt("other")).is_err());
    let launched = prepared.apply(launch("baseline-1")).unwrap();
    for field in 0..7 {
        let mut receipt = receipt(&event);
        match field {
            0 => receipt.trial_id = "other".into(),
            1 => receipt.candidate_id = "other".into(),
            2 => receipt.candidate_digest = artifact_digest(b"wrong"),
            3 => receipt.phase = Phase::Selection,
            4 => receipt.study_id = "other".into(),
            5 => receipt.evaluator_digest = artifact_digest(b"wrong"),
            _ => receipt.coverage.case_ids.clear(),
        }
        assert!(launched.apply(StudyEvent::Recorded { receipt }).is_err());
    }
    assert_eq!(launched.revision(), 3);
}

#[test]
fn settled_attempts_cannot_be_reused_or_completed_late() {
    let completed = completed_baseline();
    assert!(completed.apply(baseline_prepare()).is_err());
    assert!(completed.apply(recorded(&baseline_prepare())).is_err());
    let next = completed
        .apply(selection_prepare("selection-1"))
        .unwrap()
        .apply(launch("selection-1"))
        .unwrap();
    assert!(next.apply(recorded(&baseline_prepare())).is_err());
    for launched in [false, true] {
        let mut pending = running().apply(baseline_prepare()).unwrap();
        if launched {
            pending = pending.apply(launch("baseline-1")).unwrap();
        }
        let interrupted = pending.apply(interrupt("baseline-1")).unwrap();
        for event in [
            baseline_prepare(),
            StudyEvent::Finish,
            selection_prepare("selection-1"),
            recorded(&baseline_prepare()),
        ] {
            assert!(interrupted.apply(event).is_err());
        }
        let retry = prepare(
            "baseline-2",
            "baseline",
            plan().baseline_digest,
            Phase::Baseline,
        );
        assert!(interrupted.apply(retry).is_ok());
    }
}

#[test]
fn unsuccessful_baseline_does_not_unlock_selection_or_finish() {
    for status in [
        TrialStatus::Failed,
        TrialStatus::TimedOut,
        TrialStatus::BudgetExceeded,
        TrialStatus::Cancelled,
    ] {
        let mut failed = receipt(&baseline_prepare());
        failed.status = status;
        failed.metrics[0].measurement = Measurement::Unknown {
            reason: UnknownReason::NotMeasured,
        };
        let launched = running()
            .apply(baseline_prepare())
            .unwrap()
            .apply(launch("baseline-1"))
            .unwrap();
        let snapshot = launched
            .apply(StudyEvent::Recorded { receipt: failed })
            .unwrap();
        assert!(snapshot.apply(selection_prepare("selection-1")).is_err());
        assert!(snapshot.apply(StudyEvent::Finish).is_err());
    }
}

#[test]
fn selection_admits_only_plan_config_digests_and_stable_labels() {
    let baseline = completed_baseline();
    let invalid = prepare(
        "selection-1",
        "candidate-1",
        artifact_digest(b"unregistered"),
        Phase::Selection,
    );
    assert!(baseline.apply(invalid).is_err());
    let selected = complete(&baseline, selection_prepare("selection-1"));
    let digest = receipt(&selection_prepare("selection-2")).candidate_digest;
    for label in ["alias", "baseline"] {
        assert!(selected
            .apply(prepare(
                "selection-2",
                label,
                digest.clone(),
                Phase::Selection
            ))
            .is_err());
    }
    assert!(selected.apply(selection_prepare("selection-2")).is_ok());
}

#[test]
fn preparations_consume_trial_limit_even_when_interrupted() {
    let mut p = plan();
    p.budgets.max_trials = 2;
    let mut snapshot = StudySnapshot::new(p)
        .unwrap()
        .apply(StudyEvent::Begin)
        .unwrap();
    for id in ["trial-1", "trial-2"] {
        let event = prepare(id, "baseline", plan().baseline_digest, Phase::Baseline);
        snapshot = snapshot.apply(event).unwrap().apply(interrupt(id)).unwrap();
    }
    assert!(snapshot.apply(baseline_prepare()).is_err());
}

#[test]
fn cancellation_is_terminal_including_with_pending_trials() {
    let prepared = running().apply(baseline_prepare()).unwrap();
    let launched = prepared.apply(launch("baseline-1")).unwrap();
    for snapshot in [
        StudySnapshot::new(plan()).unwrap(),
        running(),
        prepared,
        launched,
        completed_baseline().apply(StudyEvent::Finish).unwrap(),
    ] {
        let terminal = if snapshot.status() == StudyStatus::Deferred {
            snapshot
        } else {
            snapshot.apply(StudyEvent::Cancel).unwrap()
        };
        assert!(matches!(
            terminal.status(),
            StudyStatus::Cancelled | StudyStatus::Deferred
        ));
        for event in [
            StudyEvent::Begin,
            baseline_prepare(),
            launch("baseline-1"),
            recorded(&baseline_prepare()),
            interrupt("baseline-1"),
            StudyEvent::Cancel,
            StudyEvent::Finish,
        ] {
            assert!(terminal.apply(event).is_err());
        }
    }
}

#[test]
fn launched_roundtrip_preserves_pending_state_without_implicit_retry() {
    let launched = running()
        .apply(baseline_prepare())
        .unwrap()
        .apply(launch("baseline-1"))
        .unwrap();
    let restored: StudySnapshot =
        serde_json::from_slice(&serde_json::to_vec(&launched).unwrap()).unwrap();
    assert_eq!(restored, launched);
    let retry = prepare(
        "baseline-2",
        "baseline",
        plan().baseline_digest,
        Phase::Baseline,
    );
    for event in [
        baseline_prepare(),
        retry,
        launch("baseline-1"),
        StudyEvent::Finish,
    ] {
        assert!(restored.apply(event).is_err());
    }
    assert!(restored.apply(recorded(&baseline_prepare())).is_ok());
}
