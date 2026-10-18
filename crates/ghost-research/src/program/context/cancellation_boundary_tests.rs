use super::*;
use crate::campaign::adaptive::AdaptivePolicy;
use std::path::Path;
use std::process::Command;

#[test]
fn cancellation_winning_before_proposal_publication_settles_known_response() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("store");
    let output = Command::new("python")
        .args(["-c", "import sys; print(sys.executable)"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let python = String::from_utf8(output.stdout).unwrap().trim().into();
    let id = "publication-boundary";
    bundle::init_adaptive(
        bundle::InitOptions {
            store: root.clone(),
            study_id: id.into(),
            benchmark_root: Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../research/context-selection"),
            python,
            exploration_root: None,
            confirmation_root: None,
        },
        AdaptivePolicy {
            schema_version: 1,
            endpoint: "http://127.0.0.1:11434/v1/chat/completions".into(),
            model: "not-invoked".into(),
            max_proposals: 1,
            max_proposal_time_ms: 1000,
        },
    )
    .unwrap();
    let (snapshot, bundle) = bundle::load(&root, id).unwrap();
    let store = FileStudyStore::open(&root, super::super::SNAPSHOT_BYTES).unwrap();
    let owner = store.try_own(id).unwrap();
    let mut cx = Context {
        root: root.clone(),
        id: id.into(),
        store,
        owner,
        snapshot,
        bundle,
        live: Instant::now(),
    };
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES).unwrap();
    let evidence = artifacts.put(b"fixture baseline evidence").unwrap();
    cx.apply(StudyEvent::Begin).unwrap();
    cx.apply(event(CampaignEvent::ReserveScheduled {
        attempt_id: "baseline".into(),
        candidate_digest: cx.snapshot.plan().baseline_digest.clone(),
        purpose: Purpose::Baseline,
        now_ms: now_ms().unwrap(),
        bytes: crate::campaign::disk::TRIAL_CAPACITY,
        dataset_digest: cx.snapshot.plan().benchmark_digest.clone(),
    }))
    .unwrap();
    cx.apply(event(CampaignEvent::LaunchIntent {
        attempt_id: "baseline".into(),
        nonce: "fixture-only".into(),
        now_ms: now_ms().unwrap(),
    }))
    .unwrap();
    cx.apply(event(CampaignEvent::Observed {
        attempt_id: "baseline".into(),
        successful: true,
        unknown_effect: false,
        now_ms: now_ms().unwrap(),
        elapsed_ms: 1,
        artifacts: vec![evidence],
    }))
    .unwrap();
    cx.apply(event(CampaignEvent::ReserveScheduled {
        attempt_id: "proposal-0".into(),
        candidate_digest: artifact_digest(b"fixture request"),
        purpose: Purpose::Proposal,
        now_ms: now_ms().unwrap(),
        bytes: crate::campaign::disk::PROPOSAL_CAPACITY,
        dataset_digest: cx.snapshot.plan().benchmark_digest.clone(),
    }))
    .unwrap();
    cx.apply(event(CampaignEvent::LaunchIntent {
        attempt_id: "proposal-0".into(),
        nonce: "fixture-only".into(),
        now_ms: now_ms().unwrap(),
    }))
    .unwrap();
    let raw = r#"{"choices":[{"finish_reason":"stop","message":{"content":"{\"kind\":\"stop\",\"reason\":\"Fixture done\"}"}}]}"#;
    let response = artifacts.put(raw.as_bytes()).unwrap();
    let completed = event(CampaignEvent::ProposalObserved {
        attempt_id: "proposal-0".into(),
        raw_response: raw.into(),
        now_ms: now_ms().unwrap(),
        elapsed_ms: 1,
        artifacts: vec![response.clone()],
    });
    // Exact deterministic race: durable cancellation is newer than cx.snapshot.
    let cancelled = cx.store.request_cancel(id, cx.snapshot.revision()).unwrap();
    assert!(cancelled.revision() > cx.snapshot.revision());
    let result = cx.apply(completed);
    assert!(
        result.is_ok(),
        "completed response was lost at cancellation publication boundary: {result:?}"
    );
    let reopened = cx.store.load(id).unwrap();
    let ledger = project(&reopened).unwrap();
    assert!(ledger.cancel_requested);
    let attempt = &ledger.attempts["proposal-0"];
    assert!(attempt.observed);
    assert!(!attempt.successful);
    assert!(!attempt.unknown_effect);
    assert!(ledger.proposal_outcomes.is_empty());
    assert_eq!(artifacts.read(&response).unwrap(), raw.as_bytes());
}
