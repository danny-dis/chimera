pub use ghost_research::{contracts, pilot};
#[path = "../src/compare.rs"]
mod compare;

use compare::{evaluate, selection_improves, ComparisonInput};
use contracts::FindingDecision::{Adopt, Defer, Reject};
use pilot::wire::{QueryScore, Scores, Summary};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn digest(byte: char) -> String {
    format!("sha256:{}", byte.to_string().repeat(64))
}

fn scores(values: [usize; 2], denominators: [usize; 2], fp: bool) -> Scores {
    let rows = (0..2)
        .map(|i| QueryScore {
            query_id: format!("q{i}"),
            cohort: format!("c{i}"),
            obligations_total: denominators[i],
            obligations_satisfied: values[i],
            recall: Some(values[i] as f64 / denominators[i] as f64),
            false_positive: false,
        })
        .chain(std::iter::once(QueryScore {
            query_id: "negative".into(),
            cohort: "negative".into(),
            obligations_total: 0,
            obligations_satisfied: 0,
            recall: None,
            false_positive: fp,
        }))
        .collect::<Vec<_>>();
    Scores {
        schema_version: 1,
        benchmark_digest: digest('a').parse().unwrap(),
        summary: Summary {
            macro_obligation_recall: rows[..2].iter().map(|r| r.recall.unwrap()).sum::<f64>() / 2.0,
            negative_false_positive_count: usize::from(fp),
            positive_queries: 2,
            negative_queries: 1,
            fully_satisfied_obligations: values.iter().sum(),
            cohort_recalls: rows[..2]
                .iter()
                .map(|r| (r.cohort.clone(), r.recall.unwrap()))
                .collect(),
        },
        query_results: rows,
    }
}

fn input() -> ComparisonInput {
    let identity = json!({"benchmark_digest":digest('a'), "source_digest":digest('b'),
        "evaluator_digest":digest('c'), "policy_digest":digest('d'), "environment_digest":digest('e')});
    serde_json::from_value(json!({
        "baseline": scores([1, 1], [4, 4], true), "candidate": scores([2, 2], [4, 4], false),
        "expected_identity": identity, "baseline_identity": identity, "candidate_identity": identity,
        "expected_coverage": [
            {"query_id":"q0","cohort":"c0","obligations_total":4},
            {"query_id":"q1","cohort":"c1","obligations_total":4},
            {"query_id":"negative","cohort":"negative","obligations_total":0}],
        "policy_violation":"none", "evidence_authoritative":true, "comparable":true,
        "full_fidelity":true, "reproduced":true, "confirmation":true,
        "required_trials_succeeded":true, "cost_known":true, "evidence_kind":"descriptive_corpus"
    })).unwrap()
}

fn changed(field: &str, value: Value) -> ComparisonInput {
    let mut wire = serde_json::to_value(input()).unwrap();
    wire[field] = value;
    serde_json::from_value(wire).unwrap()
}

#[test]
fn complete_improvement_is_scoped_adopt_and_deterministic() {
    let input = input();
    let result = evaluate(&input);
    assert_eq!(result.decision, Adopt);
    assert!(result.adoption_eligible);
    assert_eq!(result.reasons, vec!["deterministic_corpus_improvement"]);
    assert_eq!(result, evaluate(&input));
    assert!(selection_improves(
        input.baseline.as_ref().unwrap(),
        input.candidate.as_ref().unwrap()
    ));
}

#[test]
fn trusted_policy_rejection_precedes_missing_or_compromised_metrics() {
    let mut value = serde_json::to_value(input()).unwrap();
    value["policy_violation"] = json!("trusted_attributable");
    for field in [
        "baseline",
        "candidate",
        "baseline_identity",
        "candidate_identity",
    ] {
        value[field] = Value::Null;
    }
    for field in [
        "evidence_authoritative",
        "full_fidelity",
        "comparable",
        "cost_known",
        "required_trials_succeeded",
        "reproduced",
        "confirmation",
    ] {
        value[field] = json!(false);
    }
    let result = evaluate(&serde_json::from_value(value).unwrap());
    assert_eq!(result.decision, Reject);
    assert_eq!(result.reasons, vec!["attributable_policy_violation"]);
    assert!(!result.adoption_eligible);
}

#[test]
fn uncertain_attribution_defers_even_with_good_scores() {
    let result = evaluate(&changed("policy_violation", json!("uncertain_attribution")));
    assert_eq!(result.decision, Defer);
    assert_eq!(result.reasons, vec!["uncertain_policy_attribution"]);
}

#[test]
fn every_missing_or_untrusted_gate_defers() {
    for (field, value, reason) in [
        (
            "evidence_authoritative",
            json!(false),
            "evidence_not_authoritative",
        ),
        ("comparable", json!(false), "incomparable_evidence"),
        ("full_fidelity", json!(false), "not_full_fidelity"),
        (
            "required_trials_succeeded",
            json!(false),
            "required_trial_unsuccessful",
        ),
        ("cost_known", json!(false), "unknown_cost"),
        ("baseline", Value::Null, "missing_baseline"),
        ("candidate", Value::Null, "missing_candidate"),
        ("baseline_identity", Value::Null, "identity_mismatch"),
        ("candidate_identity", Value::Null, "identity_mismatch"),
        ("confirmation", json!(false), "missing_confirmation"),
        ("reproduced", json!(false), "reproduction_unconfirmed"),
    ] {
        let result = evaluate(&changed(field, value));
        assert_eq!(result.decision, Defer, "{field}");
        assert_eq!(result.reasons, vec![reason], "{field}");
        assert!(!result.adoption_eligible);
    }
}

#[test]
fn identities_are_exact_for_each_trial_and_each_context_field() {
    for trial in ["baseline_identity", "candidate_identity"] {
        for field in [
            "benchmark_digest",
            "source_digest",
            "evaluator_digest",
            "policy_digest",
            "environment_digest",
        ] {
            let mut wire = serde_json::to_value(input()).unwrap();
            wire[trial][field] = json!(digest('f'));
            let result = evaluate(&serde_json::from_value(wire).unwrap());
            assert_eq!(result.decision, Defer, "{trial}.{field}");
            assert_eq!(result.reasons, vec!["identity_mismatch"]);
        }
    }
}

#[test]
fn scores_must_bind_expected_digest_and_exact_coverage_not_matching_aggregates() {
    for trial in ["baseline", "candidate"] {
        for mutation in 0..8 {
            let mut value = input();
            let score = if trial == "baseline" {
                value.baseline.as_mut().unwrap()
            } else {
                value.candidate.as_mut().unwrap()
            };
            match mutation {
                0 => score.benchmark_digest = digest('f').parse().unwrap(),
                1 => score.query_results[0].query_id = "unknown".into(),
                2 => score.query_results[0].query_id = "q1".into(),
                3 => score.query_results[0].cohort = "wrong".into(),
                4 => score.query_results[0].obligations_total += 1,
                5 => {
                    score.query_results.pop();
                }
                6 => score.query_results.push(score.query_results[0].clone()),
                _ => score.schema_version = 2,
            }
            assert_eq!(evaluate(&value).decision, Defer, "{trial}/{mutation}");
        }
    }
    let mut value = input();
    for score in [&mut value.baseline, &mut value.candidate] {
        score.as_mut().unwrap().query_results[0].query_id = "shared-forgery".into();
    }
    assert_eq!(evaluate(&value).decision, Defer);
}

#[test]
fn invalid_empty_or_duplicate_expected_coverage_defers() {
    for coverage in [
        json!([]),
        json!([
        {"query_id":"q0","cohort":"c0","obligations_total":4},
        {"query_id":"q0","cohort":"c0","obligations_total":4}]),
        json!([
        {"query_id":"","cohort":"c0","obligations_total":4}]),
    ] {
        assert_eq!(
            evaluate(&changed("expected_coverage", coverage)).decision,
            Defer
        );
    }
}

#[test]
fn ties_and_regressions_reject_without_requiring_positive_confirmation() {
    for candidate in [
        scores([1, 1], [4, 4], true),
        scores([0, 1], [4, 4], false),
        scores([4, 0], [4, 4], false),
        scores([2, 2], [4, 4], true),
    ] {
        let mut value = input();
        if candidate.summary.negative_false_positive_count == 1
            && candidate.summary.macro_obligation_recall > 0.25
        {
            value.baseline = Some(scores([1, 1], [4, 4], false));
        }
        value.candidate = Some(candidate);
        value.confirmation = false;
        value.reproduced = false;
        let result = evaluate(&value);
        assert_eq!(result.decision, Reject);
        assert_eq!(result.reasons, vec!["no_improvement"]);
        assert!(!result.adoption_eligible);
    }
}

#[test]
fn both_primary_objectives_must_strictly_improve() {
    let pairs = [
        (
            scores([2, 0], [2, 10], true),
            scores([0, 3], [2, 10], false),
        ),
        (
            scores([0, 4], [2, 10], true),
            scores([1, 3], [2, 10], false),
        ),
    ];
    for (mut base, mut candidate) in pairs {
        // One cohort avoids masking the independent primary-objective rule with a cohort breach.
        for score in [&mut base, &mut candidate] {
            for row in &mut score.query_results[..2] {
                row.cohort = "all".into();
            }
            score.summary.cohort_recalls =
                BTreeMap::from([("all".into(), score.summary.macro_obligation_recall)]);
        }
        assert!(!selection_improves(&base, &candidate));
    }
}

#[test]
fn helper_rejects_invalid_numbers_denominators_and_summary_forgery() {
    for mutation in 0..12 {
        let value = input();
        let mut candidate = value.candidate.unwrap();
        match mutation {
            0 => candidate.summary.macro_obligation_recall = f64::NAN,
            1 => candidate
                .summary
                .cohort_recalls
                .insert("c0".into(), f64::INFINITY)
                .map(|_| ())
                .unwrap(),
            2 => candidate.query_results[0].recall = Some(f64::NEG_INFINITY),
            3 => candidate.query_results[0].obligations_satisfied = 5,
            4 => candidate.summary.fully_satisfied_obligations += 1,
            5 => candidate.summary.positive_queries += 1,
            6 => candidate.summary.negative_queries += 1,
            7 => candidate.summary.negative_false_positive_count += 1,
            8 => candidate.query_results[2].recall = Some(0.0),
            9 => candidate.query_results[0].false_positive = true,
            10 => candidate
                .summary
                .cohort_recalls
                .insert("extra".into(), 1.0)
                .map(|_| ())
                .unwrap_or(()),
            _ => candidate.query_results[0].recall = None,
        }
        assert!(
            !selection_improves(value.baseline.as_ref().unwrap(), &candidate),
            "{mutation}"
        );
        let mut changed = input();
        changed.candidate = Some(candidate);
        assert_eq!(evaluate(&changed).decision, Defer, "{mutation}");
    }
}

#[test]
fn coverage_order_is_not_identity() {
    let mut value = input();
    value.candidate.as_mut().unwrap().query_results.reverse();
    value.expected_coverage.reverse();
    assert_eq!(evaluate(&value).decision, Adopt);
}

#[test]
fn fixture_adopt_is_never_consumer_eligible_and_confirmatory_claims_are_unsupported() {
    let fixture = evaluate(&changed("evidence_kind", json!("fixture_conformance")));
    assert_eq!(fixture.decision, Adopt);
    assert!(!fixture.adoption_eligible);
    let unsupported = evaluate(&changed("evidence_kind", json!("confirmatory_study")));
    assert_eq!(unsupported.decision, Defer);
    assert!(!unsupported.adoption_eligible);
}

#[test]
fn strict_wire_rejects_unknown_fields_bad_enums_and_missing_gate_flags() {
    for pointer in [
        "",
        "/expected_identity",
        "/baseline_identity",
        "/candidate_identity",
        "/expected_coverage/0",
    ] {
        let mut value = serde_json::to_value(input()).unwrap();
        value
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("extra".into(), json!(true));
        assert!(
            serde_json::from_value::<ComparisonInput>(value).is_err(),
            "{pointer}"
        );
    }
    for field in [
        "evidence_authoritative",
        "confirmation",
        "reproduced",
        "cost_known",
    ] {
        let mut value = serde_json::to_value(input()).unwrap();
        value.as_object_mut().unwrap().remove(field);
        assert!(
            serde_json::from_value::<ComparisonInput>(value).is_err(),
            "{field}"
        );
    }
    assert!(serde_json::from_value::<ComparisonInput>({
        let mut value = serde_json::to_value(input()).unwrap();
        value["policy_violation"] = json!("probably_safe");
        value
    })
    .is_err());
    let mut result = serde_json::to_value(evaluate(&input())).unwrap();
    result["extra"] = json!(true);
    assert!(serde_json::from_value::<compare::ComparisonDecision>(result).is_err());
}
