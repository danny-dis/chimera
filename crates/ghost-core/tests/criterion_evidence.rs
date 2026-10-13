use ghost_core::{
    acceptance::{AcceptanceContract, CriterionEvidence, CriterionResult, CriterionStatus},
    NLSpec,
};

const BASE_COMMIT: &str = "36bbc17d7f72d2f61f857587ee2283888c5c05bd";
const CANDIDATE_TREE: &str = "0123456789abcdef0123456789abcdef01234567";

fn spec() -> NLSpec {
    NLSpec {
        description: "Preserve exact requirements".into(),
        target_language: Some("rust".into()),
        target_platform: Some("windows".into()),
        constraints: vec!["No normalization".into()],
        acceptance_criteria: vec!["criterion one".into(), "criterion two".into()],
        references: vec!["docs/contract.md".into()],
    }
}

#[test]
fn accepts_a_complete_passing_evidence_report() {
    let contract = AcceptanceContract::new(&spec(), BASE_COMMIT, "policy-v1").unwrap();
    let evidence = CriterionEvidence::new(
        &contract,
        CANDIDATE_TREE,
        vec![
            CriterionResult::new(
                "criterion-1",
                CriterionStatus::Passed,
                "evaluator-a",
                vec!["receipt://one".into()],
            )
            .unwrap(),
            CriterionResult::new(
                "criterion-2",
                CriterionStatus::Passed,
                "evaluator-a",
                vec!["receipt://two".into()],
            )
            .unwrap(),
        ],
    )
    .unwrap();

    assert_eq!(
        contract.validate_evidence(&evidence, CANDIDATE_TREE),
        Ok(())
    );
}
