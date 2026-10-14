#![allow(dead_code)]

use ghost_research::contracts::*;
use ghost_research::identity::artifact_digest;
use ghost_research::state::{StudyEvent, StudySnapshot};

pub fn plan() -> StudyPlan {
    let candidate = CandidateConfig {
        case_sensitive: false,
        path_weight: 2,
        body_weight: 1,
        min_match_score: 0,
        chunk_bytes: 256,
        overlap_bytes: 32,
    };
    StudyPlan {
        schema_version: 1,
        study_id: "study-1".into(),
        question: "Does this configuration conform to the fixture?".into(),
        claim_scope: "Synthetic fixture only; no adoption authority".into(),
        evidence_kind: EvidenceKind::FixtureConformance,
        execution_mode: ExecutionMode::TrustedLocalConfig,
        baseline_digest: artifact_digest(b"synthetic baseline"),
        benchmark_digest: artifact_digest(b"synthetic benchmark"),
        evaluator_digest: artifact_digest(b"synthetic evaluator"),
        policy_digest: artifact_digest(b"synthetic policy"),
        expected_case_ids: vec!["case-1".into()],
        expected_cohort_ids: vec!["cohort-1".into()],
        metrics: vec![MetricSpec {
            name: MetricName::parse("recall").unwrap(),
            unit: MetricUnit::Ratio,
            direction: MetricDirection::Maximize,
            bounds: MetricBounds { min: 0.0, max: 1.0 },
            coverage: CoverageRequirement {
                min_cases: 1,
                min_cohorts: 1,
            },
        }],
        budgets: BudgetLimits {
            max_trials: 4,
            max_candidates: 1,
            max_wall_time_ms: 10_000,
            max_trial_time_ms: 1_000,
            max_context_bytes: 4_096,
            max_output_bytes: 4_096,
        },
        candidate_search_space: CandidateSearchSpace {
            candidates: vec![candidate],
        },
    }
}

pub fn prepare(attempt: &str, label: &str, digest: Digest, phase: Phase) -> StudyEvent {
    StudyEvent::Prepare {
        attempt_id: attempt.into(),
        candidate_id: label.into(),
        candidate_digest: digest,
        phase,
    }
}

pub fn baseline(attempt: &str, label: &str) -> StudyEvent {
    prepare(attempt, label, plan().baseline_digest, Phase::Baseline)
}

pub fn baseline_prepare() -> StudyEvent {
    baseline("baseline-1", "baseline")
}

pub fn launch(id: &str) -> StudyEvent {
    StudyEvent::Launched {
        attempt_id: id.into(),
    }
}

pub fn interrupt(id: &str) -> StudyEvent {
    StudyEvent::Interrupted {
        attempt_id: id.into(),
    }
}

pub fn recorded(prepared: &StudyEvent) -> StudyEvent {
    StudyEvent::Recorded {
        receipt: receipt(prepared),
    }
}

pub fn reject(snapshot: &StudySnapshot, events: impl IntoIterator<Item = StudyEvent>) {
    for event in events {
        assert!(snapshot.apply(event).is_err());
    }
}

pub fn apply_all(
    snapshot: StudySnapshot,
    events: impl IntoIterator<Item = StudyEvent>,
) -> StudySnapshot {
    events
        .into_iter()
        .try_fold(snapshot, |s, event| s.apply(event))
        .unwrap()
}

pub fn prepared() -> StudySnapshot {
    running().apply(baseline_prepare()).unwrap()
}

pub fn launched() -> StudySnapshot {
    prepared().apply(launch("baseline-1")).unwrap()
}

pub fn selection_prepare(attempt_id: &str) -> StudyEvent {
    StudyEvent::Prepare {
        attempt_id: attempt_id.into(),
        candidate_id: "candidate-1".into(),
        candidate_digest: artifact_digest(
            &serde_json::to_vec(&plan().candidate_search_space.candidates[0]).unwrap(),
        ),
        phase: Phase::Selection,
    }
}

pub fn receipt(prepared: &StudyEvent) -> TrialReceipt {
    let StudyEvent::Prepare {
        attempt_id,
        candidate_id,
        candidate_digest,
        phase,
    } = prepared
    else {
        panic!("receipt fixture requires a preparation");
    };
    let plan = plan();
    TrialReceipt {
        schema_version: 1,
        study_id: plan.study_id,
        trial_id: attempt_id.clone(),
        candidate_id: candidate_id.clone(),
        candidate_digest: candidate_digest.clone(),
        phase: *phase,
        status: TrialStatus::Completed,
        benchmark_digest: plan.benchmark_digest,
        evaluator_digest: plan.evaluator_digest,
        policy_digest: plan.policy_digest,
        coverage: Coverage {
            case_ids: plan.expected_case_ids,
            cohort_ids: plan.expected_cohort_ids,
        },
        metrics: vec![MetricObservation {
            name: MetricName::parse("recall").unwrap(),
            measurement: Measurement::Known { value: 0.8 },
        }],
    }
}

pub fn running() -> StudySnapshot {
    StudySnapshot::new(plan())
        .unwrap()
        .apply(StudyEvent::Begin)
        .unwrap()
}

pub fn completed_baseline() -> StudySnapshot {
    complete(&running(), baseline_prepare())
}

pub fn complete(snapshot: &StudySnapshot, prepared: StudyEvent) -> StudySnapshot {
    let receipt = receipt(&prepared);
    snapshot
        .apply(prepared)
        .unwrap()
        .apply(StudyEvent::Launched {
            attempt_id: receipt.trial_id.clone(),
        })
        .unwrap()
        .apply(StudyEvent::Recorded { receipt })
        .unwrap()
}
