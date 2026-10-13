use ghost_core::{
    acceptance::{AcceptanceContract, CriterionEvidence},
    NLSpec,
};
const BASE: &str = "36bbc17d7f72d2f61f857587ee2283888c5c05bd";
#[test]
fn rejects_blank_optional_and_collection_spec_fields() {
    for field in [
        "target_language",
        "target_platform",
        "constraints",
        "references",
    ] {
        let mut spec = NLSpec::new("Create a file").add_acceptance("file exists");
        match field {
            "target_language" => spec.target_language = Some("  ".into()),
            "target_platform" => spec.target_platform = Some("\t".into()),
            "constraints" => spec.constraints = vec!["valid".into(), " ".into()],
            _ => spec.references = vec![" ".into()],
        }
        assert!(
            AcceptanceContract::new(&spec, BASE, "policy-v1").is_err(),
            "accepted blank {field}"
        );
    }
}

const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

fn frozen() -> AcceptanceContract {
    AcceptanceContract::new(
        &NLSpec::new("Create a file")
            .with_language("rust")
            .with_platform("windows")
            .add_constraint("Do not publish")
            .add_acceptance("file exists")
            .add_reference("docs/input.md"),
        BASE,
        "policy-v1",
    )
    .unwrap()
}
fn report() -> CriterionEvidence {
    use ghost_core::acceptance::{CriterionResult, CriterionStatus};
    CriterionEvidence::new(
        &frozen(),
        TREE,
        vec![CriterionResult::new(
            "criterion-1",
            CriterionStatus::Passed,
            "trusted-evaluator",
            vec!["receipt://case-1".into()],
        )
        .unwrap()],
    )
    .unwrap()
}

#[test]
fn rejects_tampering_every_frozen_identity_field() {
    let original = frozen();
    for field in [
        "description",
        "target_language",
        "target_platform",
        "constraints",
        "references",
        "base_commit",
        "policy_id",
    ] {
        let mut value = serde_json::to_value(report()).unwrap();
        match field {
            "base_commit" => value["contract"][field] = serde_json::json!(TREE),
            "policy_id" => value["contract"][field] = serde_json::json!("weaker-policy"),
            "constraints" | "references" => {
                value["contract"]["spec"][field] = serde_json::json!([])
            }
            _ => value["contract"]["spec"][field] = serde_json::json!("changed"),
        }
        let modified: CriterionEvidence = serde_json::from_value(value).unwrap();
        assert!(
            original.validate_evidence(&modified, TREE).is_err(),
            "accepted tampered {field}"
        );
    }
}

#[test]
fn rejects_duplicate_and_unknown_results_even_at_correct_count() {
    let mut value = serde_json::to_value(report()).unwrap();
    value["results"][0]["criterion_id"] = serde_json::json!("unknown");
    let unknown: CriterionEvidence = serde_json::from_value(value).unwrap();
    assert!(frozen().validate_evidence(&unknown, TREE).is_err());
    let spec = NLSpec::new("Create files")
        .add_acceptance("one exists")
        .add_acceptance("two exists");
    let c = AcceptanceContract::new(&spec, BASE, "policy-v1").unwrap();
    use ghost_core::acceptance::{CriterionResult, CriterionStatus};
    let r = CriterionResult::new(
        "criterion-1",
        CriterionStatus::Passed,
        "evaluator",
        vec!["receipt://1".into()],
    )
    .unwrap();
    let duplicated = CriterionEvidence::new(&c, TREE, vec![r.clone(), r]).unwrap();
    assert!(c.validate_evidence(&duplicated, TREE).is_err());
}

#[test]
fn rejects_unsupported_versions_at_deserialization() {
    let mut c = serde_json::to_value(frozen()).unwrap();
    c["schema_version"] = serde_json::json!(2);
    assert!(serde_json::from_value::<AcceptanceContract>(c).is_err());
    let mut e = serde_json::to_value(report()).unwrap();
    e["schema_version"] = serde_json::json!(2);
    assert!(serde_json::from_value::<CriterionEvidence>(e).is_err());
}

#[test]
fn rejects_unknown_fields_at_every_schema_level() {
    for path in [
        vec![],
        vec!["contract"],
        vec!["contract", "spec"],
        vec!["contract", "criteria", "0"],
        vec!["results", "0"],
    ] {
        let mut value = serde_json::to_value(report()).unwrap();
        let mut target = &mut value;
        for key in path {
            target = if key == "0" {
                &mut target[0]
            } else {
                &mut target[key]
            };
        }
        target["forged"] = serde_json::json!(true);
        assert!(serde_json::from_value::<CriterionEvidence>(value).is_err());
    }
}

#[test]
fn rejects_missing_schema_version_without_legacy_promotion() {
    let mut c = serde_json::to_value(frozen()).unwrap();
    c.as_object_mut().unwrap().remove("schema_version");
    assert!(serde_json::from_value::<AcceptanceContract>(c).is_err());
    let mut e = serde_json::to_value(report()).unwrap();
    e.as_object_mut().unwrap().remove("schema_version");
    assert!(serde_json::from_value::<CriterionEvidence>(e).is_err());
}

#[test]
fn rejects_invalid_constructor_input_without_normalizing() {
    for base in [
        "",
        " ",
        "ABCDEF0123456789abcdef0123456789abcdef0123",
        "short",
        "0123456789abcdef0123456789abcdef0123456g",
    ] {
        assert!(
            AcceptanceContract::new(
                &NLSpec::new("Create a file").add_acceptance("exists"),
                base,
                "policy-v1"
            )
            .is_err(),
            "accepted malformed base {base}"
        );
    }
    for spec in [
        NLSpec::new("").add_acceptance("exists"),
        NLSpec::new("Create a file"),
        NLSpec::new("Create a file").add_acceptance("  "),
    ] {
        assert!(AcceptanceContract::new(&spec, BASE, "policy-v1").is_err());
    }
    assert!(AcceptanceContract::new(
        &NLSpec::new("Create a file").add_acceptance("exists"),
        BASE,
        "  "
    )
    .is_err());
}

#[test]
fn rejects_inconsistent_frozen_criterion_mapping() {
    for mode in ["id", "text", "duplicate", "missing"] {
        let mut value = serde_json::to_value(frozen()).unwrap();
        match mode {
            "id" => value["criteria"][0]["id"] = serde_json::json!("altered"),
            "text" => value["criteria"][0]["text"] = serde_json::json!("weakened"),
            "duplicate" => {
                let item = value["criteria"][0].clone();
                value["criteria"].as_array_mut().unwrap().push(item);
            }
            _ => value["criteria"] = serde_json::json!([]),
        }
        assert!(
            serde_json::from_value::<AcceptanceContract>(value).is_err(),
            "accepted {mode}"
        );
    }
}

#[test]
fn assessed_results_require_evaluator_and_real_reference_claims() {
    use ghost_core::acceptance::{CriterionResult, CriterionStatus};
    for status in [CriterionStatus::Passed, CriterionStatus::Failed] {
        assert!(CriterionResult::new(
            "criterion-1",
            status.clone(),
            "  ",
            vec!["receipt://1".into()]
        )
        .is_err());
        assert!(CriterionResult::new("criterion-1", status.clone(), "evaluator", vec![]).is_err());
        assert!(
            CriterionResult::new("criterion-1", status, "evaluator", vec![" ".into()]).is_err()
        );
    }
    assert!(CriterionResult::new(" ", CriterionStatus::Unverified, "", vec![]).is_err());
}

#[test]
fn failed_and_unverified_results_are_representable_but_never_accept() {
    use ghost_core::acceptance::{CriterionResult, CriterionStatus};
    for status in [CriterionStatus::Failed, CriterionStatus::Unverified] {
        let r = CriterionResult::new(
            "criterion-1",
            status,
            "evaluator",
            vec!["receipt://failure".into()],
        )
        .unwrap();
        let e = CriterionEvidence::new(&frozen(), TREE, vec![r]).unwrap();
        let round: CriterionEvidence =
            serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
        assert!(frozen().validate_evidence(&round, TREE).is_err());
    }
}

#[test]
fn candidate_identity_must_be_literal_lowercase_git_tree() {
    for tree in ["", "short", "ABCDEF0123456789abcdef0123456789abcdef0123"] {
        assert!(CriterionEvidence::new(&frozen(), tree, vec![]).is_err());
    }
    assert!(frozen().validate_evidence(&report(), BASE).is_err());
}

#[test]
fn preserves_meaningful_whitespace_and_legacy_spec_json() {
    let spec = NLSpec::new(" Create a file ").add_acceptance(" file exists ");
    let c = AcceptanceContract::new(&spec, BASE, " policy-v1 ").unwrap();
    assert_eq!(c.spec().description, " Create a file ");
    assert_eq!(c.spec().acceptance_criteria[0], " file exists ");
    assert_eq!(c.policy_id(), " policy-v1 ");
    let round: NLSpec = serde_json::from_str(&serde_json::to_string(&spec).unwrap()).unwrap();
    assert_eq!(round.description, spec.description);
}

#[test]
fn valid_report_roundtrips_and_result_order_is_not_identity() {
    use ghost_core::acceptance::{CriterionResult, CriterionStatus};
    let spec = NLSpec::new("Create files")
        .add_acceptance("one exists")
        .add_acceptance("two exists");
    let c = AcceptanceContract::new(&spec, BASE, "policy-v1").unwrap();
    let results = ["criterion-2", "criterion-1"]
        .into_iter()
        .map(|id| {
            CriterionResult::new(
                id,
                CriterionStatus::Passed,
                "evaluator",
                vec![format!("receipt://{id}")],
            )
            .unwrap()
        })
        .collect();
    let e = CriterionEvidence::new(&c, TREE, results).unwrap();
    let round: CriterionEvidence =
        serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
    assert_eq!(c.validate_evidence(&round, TREE), Ok(()));
}
#[test]
fn missing_all_criterion_results_cannot_pass() {
    let contract = AcceptanceContract::new(
        &NLSpec::new("Create a file").add_acceptance("file exists"),
        BASE,
        "policy-v1",
    )
    .unwrap();
    let evidence = CriterionEvidence::new(&contract, TREE, vec![]).unwrap();
    assert!(
        contract.validate_evidence(&evidence, TREE).is_err(),
        "empty results must not vacuously pass"
    );
}
