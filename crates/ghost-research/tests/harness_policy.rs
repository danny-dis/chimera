use ghost_research::program::harness::{Policy, Stage};

#[test]
fn policy_derives_three_bounded_roles_per_round() {
    let policy: Policy =
        serde_json::from_str(r#"{"schema_version":1,"rounds":2,"experience_studies":[]}"#).unwrap();
    assert!(policy.validate(6).is_ok());
    assert!(policy.validate(5).is_err());
    assert_eq!(policy.stage(0).unwrap(), (1, Stage::General));
    assert_eq!(policy.stage(1).unwrap(), (1, Stage::Domain));
    assert_eq!(policy.stage(2).unwrap(), (1, Stage::Compose));
    assert_eq!(policy.stage(3).unwrap(), (2, Stage::General));
    assert!(policy.stage(6).is_err());
}

#[test]
fn unsupported_versions_rounds_and_unbounded_libraries_are_refused() {
    for json in [
        r#"{"schema_version":2,"rounds":1,"experience_studies":[]}"#,
        r#"{"schema_version":1,"rounds":0,"experience_studies":[]}"#,
        r#"{"schema_version":1,"rounds":5,"experience_studies":[]}"#,
        r#"{"schema_version":1,"rounds":1,"experience_studies":["same","same"]}"#,
        r#"{"schema_version":1,"rounds":1,"experience_studies":["../escape"]}"#,
        r#"{"schema_version":1,"rounds":1,"experience_studies":["a","b","c","d","e"]}"#,
    ] {
        let policy: Policy = serde_json::from_str(json).unwrap();
        assert!(
            policy.validate(3).is_err(),
            "invalid policy accepted: {json}"
        );
    }
}

#[test]
fn policy_cannot_smuggle_executable_authority_or_duplicate_keys() {
    for json in [
        r#"{"schema_version":1,"rounds":1,"experience_studies":[],"script":"unsafe.py"}"#,
        r#"{"schema_version":1,"rounds":1,"rounds":2,"experience_studies":[]}"#,
    ] {
        assert!(ghost_research::parse_strict::<Policy>(json.as_bytes(), 4096).is_err());
    }
}
