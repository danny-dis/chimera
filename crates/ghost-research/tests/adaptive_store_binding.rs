mod support;
use ghost_research::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use ghost_research::campaign::CampaignEvent;
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;
use ghost_research::ports::ArtifactStore;
use ghost_research::state::StudyEvent;
use serde_json::json;

#[test]
fn proposal_response_must_exist_on_publication_and_match_after_reopen() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let blobs = FileArtifactStore::open(root.path().join("artifacts"), 4096).unwrap();
    let reference = blobs.put(b"fixture evidence").unwrap();
    let mut plan = support::plan();
    plan.budgets.max_trials = 8;
    let configured: CampaignEvent = serde_json::from_value(json!({"kind":"configure_adaptive","manifest":reference,"started_ms":1,"evidence_limit":4_000_000_000u64,"bundle_bytes":1024,"confirmation_dataset":null,"adapter_digest":artifact_digest(b"fixture adapter"),"policy":{"schema_version":1,"endpoint":"http://127.0.0.1:11434/v1/chat/completions","model":"not-invoked","max_proposals":1,"max_proposal_time_ms":1000}})).unwrap();
    let mut snapshot = store.create_configured(plan.clone(), configured).unwrap();
    let owner = store.try_own(&plan.study_id).unwrap();
    snapshot = store
        .apply(&owner, snapshot.revision(), StudyEvent::Begin)
        .unwrap();
    for wire in [
        json!({"kind":"reserve_scheduled","attempt_id":"baseline","candidate_digest":plan.baseline_digest,"purpose":"baseline","now_ms":2,"bytes":ghost_research::campaign::disk::TRIAL_CAPACITY,"dataset_digest":plan.benchmark_digest}),
        json!({"kind":"launch_intent","attempt_id":"baseline","nonce":"fixture-only","now_ms":3}),
        json!({"kind":"observed","attempt_id":"baseline","successful":true,"unknown_effect":false,"now_ms":4,"elapsed_ms":1,"artifacts":[reference]}),
        json!({"kind":"reserve_scheduled","attempt_id":"proposal-0","candidate_digest":artifact_digest(b"fixture request"),"purpose":"proposal","now_ms":5,"bytes":ghost_research::campaign::disk::PROPOSAL_CAPACITY,"dataset_digest":plan.benchmark_digest}),
        json!({"kind":"launch_intent","attempt_id":"proposal-0","nonce":"fixture-only","now_ms":6}),
    ] {
        snapshot = store
            .apply(
                &owner,
                snapshot.revision(),
                StudyEvent::Campaign {
                    event: serde_json::from_value(wire).unwrap(),
                },
            )
            .unwrap();
    }
    let raw = r#"{"choices":[{"finish_reason":"stop","message":{"content":"{\"kind\":\"stop\",\"reason\":\"Fixture\"}"}}]}"#;
    let response = ArtifactRef {
        digest: artifact_digest(raw.as_bytes()),
        byte_len: raw.len() as u64,
    };
    let observed = StudyEvent::Campaign {
        event: CampaignEvent::ProposalObserved {
            attempt_id: "proposal-0".into(),
            raw_response: raw.into(),
            now_ms: 7,
            elapsed_ms: 1,
            artifacts: vec![response.clone()],
        },
    };
    let original = std::fs::read(root.path().join("study-1.json")).unwrap();
    assert!(store
        .apply(&owner, snapshot.revision(), observed.clone())
        .is_err());
    assert_eq!(
        std::fs::read(root.path().join("study-1.json")).unwrap(),
        original
    );
    assert_eq!(blobs.put(raw.as_bytes()).unwrap(), response);
    let committed = store.apply(&owner, snapshot.revision(), observed).unwrap();
    drop(owner);
    let reopened = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    assert_eq!(reopened.load("study-1").unwrap(), committed);
    let before = std::fs::read(root.path().join("study-1.json")).unwrap();
    let path = root
        .path()
        .join("artifacts")
        .join(format!("{}.json", &response.digest.as_str()[7..]));
    let mut corrupt = raw.as_bytes().to_vec();
    corrupt[0] = b'x';
    std::fs::write(&path, &corrupt).unwrap();
    assert!(reopened.load("study-1").is_err());
    assert_eq!(
        std::fs::read(root.path().join("study-1.json")).unwrap(),
        before
    );
    assert_eq!(std::fs::read(path).unwrap(), corrupt);
}
