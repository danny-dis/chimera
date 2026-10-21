use ghost_research::contracts::*;
use ghost_research::{parse_strict, ResearchError};
use serde_json::{json, Value};

fn digest() -> String {
    format!("sha256:{}", "a".repeat(64))
}

fn config() -> Value {
    json!({"case_sensitive": false, "path_weight": 2, "body_weight": 1,
        "min_match_score": 0, "chunk_bytes": 256, "overlap_bytes": 32})
}

fn plan() -> Value {
    json!({
        "schema_version": 1, "study_id": "retrieval-v0", "question": "Does weighting help?",
        "claim_scope": "Local corpus only", "evidence_kind": "descriptive_corpus",
        "execution_mode": "trusted_local_config", "baseline_digest": digest(),
        "benchmark_digest": digest(), "evaluator_digest": digest(), "policy_digest": digest(),
        "expected_case_ids": ["case-1", "case-2"], "expected_cohort_ids": ["cohort-1"],
        "metrics": [{"name": "recall", "unit": "ratio", "direction": "maximize",
            "bounds": {"min": 0.0, "max": 1.0},
            "coverage": {"min_cases": 2, "min_cohorts": 1}}],
        "budgets": {"max_trials": 4, "max_candidates": 2, "max_wall_time_ms": 10000,
            "max_trial_time_ms": 1000, "max_context_bytes": 4096, "max_output_bytes": 4096},
        "candidate_search_space": {"candidates": [config()]}
    })
}

fn parse<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, ResearchError> {
    parse_strict(&serde_json::to_vec(value).unwrap(), 65536)
}

#[test]
fn valid_plan_and_config_round_trip() {
    let plan: StudyPlan = parse(&plan()).unwrap();
    plan.validate().unwrap();
    let serialized = serde_json::to_value(&plan).unwrap();
    assert_eq!(parse::<StudyPlan>(&serialized).unwrap(), plan);
    let config: CandidateConfig = parse(&config()).unwrap();
    config.validate().unwrap();
}

#[test]
fn digest_preserves_literal_and_rejects_normalization() {
    let valid = digest();
    assert_eq!(Digest::parse(&valid).unwrap().as_str(), valid);
    for bad in [
        valid.to_uppercase(),
        format!(" {valid}"),
        format!("{valid}\n"),
        format!("sha256:{}", "a".repeat(63)),
        format!("sha256:{}", "a".repeat(65)),
        format!("sha256:{}", "g".repeat(64)),
        format!("sha512:{}", "a".repeat(64)),
    ] {
        assert!(Digest::parse(&bad).is_err(), "accepted {bad:?}");
        assert!(parse::<Digest>(&json!(bad)).is_err());
    }
}

#[test]
fn strict_parser_rejects_duplicate_keys_in_every_container() {
    for raw in [
        r#"{"a":1,"a":2}"#,
        r#"{"nested":{"a":1,"a":2}}"#,
        r#"[{"a":1,"\u0061":2}]"#,
    ] {
        assert!(
            parse_strict::<Value>(raw.as_bytes(), 1024).is_err(),
            "{raw}"
        );
    }
}

#[test]
fn strict_parser_enforces_byte_and_depth_limits_and_complete_input() {
    assert!(matches!(
        parse_strict::<Value>(b"null", 3),
        Err(ResearchError::InputTooLarge { .. })
    ));
    assert!(parse_strict::<Value>(b"null", 0).is_err());
    assert_eq!(parse_strict::<Value>(b"null", 4).unwrap(), Value::Null);
    let at_limit = format!("{}0{}", "[".repeat(64), "]".repeat(64));
    assert!(parse_strict::<Value>(at_limit.as_bytes(), 1024).is_ok());
    let excessive = format!("{}0{}", "[".repeat(65), "]".repeat(65));
    assert!(parse_strict::<Value>(excessive.as_bytes(), 1024).is_err());
    for raw in [
        b"null null".as_slice(),
        b"",
        b"{",
        b"1e999",
        b"NaN",
        b"\xff",
    ] {
        assert!(parse_strict::<Value>(raw, 1024).is_err());
    }
}

#[test]
fn candidate_schema_has_only_bounded_data_fields() {
    for (field, value) in [
        ("path_weight", json!(17)),
        ("body_weight", json!(17)),
        ("min_match_score", json!(1000001)),
        ("chunk_bytes", json!(15)),
        ("chunk_bytes", json!(65537)),
        ("overlap_bytes", json!(256)),
        ("path_weight", json!(-1)),
        ("path_weight", json!(1.5)),
    ] {
        let mut bad = config();
        bad[field] = value;
        assert!(parse::<CandidateConfig>(&bad).is_err(), "{bad}");
    }
    let mut zero = config();
    zero["path_weight"] = json!(0);
    zero["body_weight"] = json!(0);
    assert!(parse::<CandidateConfig>(&zero).is_err());
    for field in ["executable", "path", "plugin", "context_budget"] {
        let mut bad = config();
        bad[field] = json!("not-allowed");
        assert!(parse::<CandidateConfig>(&bad).is_err());
    }
    let mut boundary = config();
    boundary["path_weight"] = json!(16);
    boundary["body_weight"] = json!(0);
    boundary["chunk_bytes"] = json!(65536);
    boundary["overlap_bytes"] = json!(65535);
    boundary["min_match_score"] = json!(1000000);
    parse::<CandidateConfig>(&boundary).unwrap();
    let mut direct: CandidateConfig = parse(&config()).unwrap();
    direct.path_weight = 17;
    assert!(direct.validate().is_err());
}

#[test]
fn study_rejects_unsupported_protocol_and_empty_claims() {
    for (field, value) in [
        ("schema_version", json!(0)),
        ("schema_version", json!(2)),
        ("execution_mode", json!("sandbox")),
        ("execution_mode", json!("arbitrary_code")),
        ("evidence_kind", json!("confirmatory_study")),
        ("question", json!("  ")),
        ("claim_scope", json!("")),
        ("extra", json!(true)),
    ] {
        let mut bad = plan();
        bad[field] = value;
        assert!(parse::<StudyPlan>(&bad).is_err(), "{bad}");
    }
    let mut direct: StudyPlan = parse(&plan()).unwrap();
    direct.evidence_kind = EvidenceKind::ConfirmatoryStudy;
    assert!(direct.validate().is_err());
    direct.evidence_kind = EvidenceKind::FixtureConformance;
    direct.validate().unwrap();
}

#[test]
fn study_rejects_unsafe_ids_empty_lists_and_duplicates() {
    for id in [
        "",
        "../study",
        "a/b",
        "a b",
        "é",
        "-leading",
        &"a".repeat(65),
    ] {
        let mut bad = plan();
        bad["study_id"] = json!(id);
        assert!(parse::<StudyPlan>(&bad).is_err(), "{id:?}");
    }
    for field in ["expected_case_ids", "expected_cohort_ids", "metrics"] {
        let mut bad = plan();
        bad[field] = json!([]);
        assert!(parse::<StudyPlan>(&bad).is_err());
        let mut bad = plan();
        let first = bad[field][0].clone();
        bad[field].as_array_mut().unwrap().push(first);
        assert!(parse::<StudyPlan>(&bad).is_err());
    }
    let mut bad = plan();
    bad["candidate_search_space"]["candidates"] = json!([]);
    assert!(parse::<StudyPlan>(&bad).is_err());
    let mut bad = plan();
    bad["candidate_search_space"]["candidates"] = json!([config(), config()]);
    assert!(parse::<StudyPlan>(&bad).is_err());
    let mut bad = plan();
    bad["expected_case_ids"][0] = json!("../case");
    assert!(parse::<StudyPlan>(&bad).is_err());
}

#[test]
fn study_rejects_bad_provenance_and_nested_unknown_fields() {
    for field in [
        "baseline_digest",
        "benchmark_digest",
        "evaluator_digest",
        "policy_digest",
    ] {
        let mut bad = plan();
        bad[field] = json!("invalid");
        assert!(parse::<StudyPlan>(&bad).is_err());
    }
    for field in ["budgets", "candidate_search_space"] {
        let mut bad = plan();
        bad[field]["unknown"] = json!(1);
        assert!(parse::<StudyPlan>(&bad).is_err());
    }
    let mut bad = plan();
    bad["metrics"][0]["bounds"]["unknown"] = json!(1);
    assert!(parse::<StudyPlan>(&bad).is_err());
}

#[test]
fn study_rejects_impossible_budgets_and_coverage() {
    for field in [
        "max_trials",
        "max_candidates",
        "max_wall_time_ms",
        "max_trial_time_ms",
        "max_context_bytes",
        "max_output_bytes",
    ] {
        let mut bad = plan();
        bad["budgets"][field] = json!(0);
        assert!(parse::<StudyPlan>(&bad).is_err(), "{field}");
    }
    for (field, value) in [("max_trial_time_ms", 10001), ("max_trials", 1)] {
        let mut bad = plan();
        bad["budgets"][field] = json!(value);
        assert!(parse::<StudyPlan>(&bad).is_err());
    }
    for (field, value) in [
        ("min_cases", 0),
        ("min_cases", 3),
        ("min_cohorts", 0),
        ("min_cohorts", 2),
    ] {
        let mut bad = plan();
        bad["metrics"][0]["coverage"][field] = json!(value);
        assert!(parse::<StudyPlan>(&bad).is_err());
    }
}

#[test]
fn metrics_use_typed_units_directions_bounds_and_unknown_measurements() {
    let spec: MetricSpec = parse(&plan()["metrics"][0]).unwrap();
    for (field, value) in [
        ("unit", json!("whatever")),
        ("direction", json!("up")),
        ("name", json!("")),
    ] {
        let mut bad = plan()["metrics"][0].clone();
        bad[field] = value;
        assert!(parse::<MetricSpec>(&bad).is_err());
    }
    let mut bad = plan()["metrics"][0].clone();
    bad["bounds"]["min"] = json!(2.0);
    assert!(parse::<MetricSpec>(&bad).is_err());
    let mut direct = spec.clone();
    direct.bounds.max = f64::INFINITY;
    assert!(direct.validate().is_err());
    for value in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        assert!(Measurement::Known { value }.validate(&spec).is_err());
    }
    Measurement::Known { value: 0.0 }.validate(&spec).unwrap();
    Measurement::Known { value: 1.0 }.validate(&spec).unwrap();
    let unknown: Measurement = parse(&json!({"status":"unknown","reason":"not_measured"})).unwrap();
    unknown.validate(&spec).unwrap();
    assert!(parse::<Measurement>(&json!({"status":"unknown"})).is_err());
    assert!(parse::<Measurement>(&json!({"status":"known","value":null})).is_err());
    assert!(parse::<Measurement>(&json!({"status":"known","value":1,"extra":0})).is_err());
}

fn receipt() -> Value {
    json!({"schema_version":1,"study_id":"retrieval-v0","trial_id":"trial-1",
        "candidate_id":"candidate-1","candidate_digest":digest(),"phase":"selection",
        "status":"completed","benchmark_digest":digest(),"evaluator_digest":digest(),
        "policy_digest":digest(), "coverage":{"case_ids":["case-1","case-2"],"cohort_ids":["cohort-1"]},
        "metrics":[{"name":"recall","measurement":{"status":"known","value":0.8}}]})
}

#[test]
fn receipt_validates_metric_bounds_coverage_and_provenance_against_plan() {
    let plan: StudyPlan = parse(&plan()).unwrap();
    let receipt: TrialReceipt = parse(&receipt()).unwrap();
    receipt.validate_against(&plan).unwrap();
    for bad in [
        {
            let mut r = receipt.clone();
            r.metrics[0].measurement = Measurement::Known { value: 1.1 };
            r
        },
        {
            let mut r = receipt.clone();
            r.coverage.case_ids.pop();
            r
        },
        {
            let mut r = receipt.clone();
            r.coverage.case_ids[0] = "unexpected".into();
            r
        },
        {
            let mut r = receipt.clone();
            r.evaluator_digest = Digest::parse(format!("sha256:{}", "b".repeat(64))).unwrap();
            r
        },
        {
            let mut r = receipt.clone();
            r.metrics[0].name = MetricName::parse("unexpected").unwrap();
            r
        },
    ] {
        assert!(bad.validate_against(&plan).is_err());
    }
    let mut unknown = receipt.clone();
    unknown.metrics[0].measurement = Measurement::Unknown {
        reason: UnknownReason::NotMeasured,
    };
    unknown.validate_against(&plan).unwrap();
    let mut failed = receipt.clone();
    failed.status = TrialStatus::Failed;
    assert!(failed.validate_against(&plan).is_err());
}

#[test]
fn findings_never_make_fixture_results_adoption_eligible() {
    let finding = json!({"schema_version":1,"study_id":"retrieval-v0","candidate_id":"candidate-1",
        "candidate_digest":digest(),"evidence_kind":"fixture_conformance","decision":"adopt",
        "adoption_eligible":false,"claim_scope":"Fixture only","rationale":"Conforms",
        "trial_ids":["trial-1"]});
    let valid: Finding = parse(&finding).unwrap();
    valid.validate().unwrap();
    let mut eligible = finding.clone();
    eligible["adoption_eligible"] = json!(true);
    assert!(parse::<Finding>(&eligible).is_err());
    let mut deploy = finding.clone();
    deploy["deploy"] = json!(true);
    assert!(parse::<Finding>(&deploy).is_err());
    let mut confirmatory = finding.clone();
    confirmatory["evidence_kind"] = json!("confirmatory_study");
    assert!(parse::<Finding>(&confirmatory).is_err());
}

#[test]
fn candidate_artifact_binds_a_valid_config_and_literal_digest() {
    let value = json!({"candidate_id":"candidate-1","config":config(),"artifact_digest":digest()});
    let artifact: CandidateArtifact = parse(&value).unwrap();
    artifact.validate().unwrap();
    let mut bad = value.clone();
    bad["artifact_digest"] = json!("SHA256:bad");
    assert!(parse::<CandidateArtifact>(&bad).is_err());
    let mut bad = value;
    bad["candidate_id"] = json!("../escape");
    assert!(parse::<CandidateArtifact>(&bad).is_err());
}
