use super::*;
use crate::campaign::{adaptive::AdaptivePolicy, Purpose};
use crate::identity::artifact_digest;
use crate::program::bundle::{self, InitOptions};
use crate::state::StudyEvent;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn bounded_cancellation_fallback_retains_adaptive_limitations_and_counts() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("store");
    let output = Command::new("python")
        .args(["-c", "import sys; print(sys.executable)"])
        .output()
        .unwrap();
    assert!(output.status.success());
    bundle::init(InitOptions {
        store: root.clone(),
        study_id: "template".into(),
        benchmark_root: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../research/context-selection"),
        python: String::from_utf8(output.stdout).unwrap().trim().into(),
        exploration_root: None,
        confirmation_root: None,
    })
    .unwrap();
    let store = FileStudyStore::open(&root, SNAPSHOT_BYTES).unwrap();
    let mut plan = store.load("template").unwrap().plan().clone();
    plan.study_id = "bounded-cancel".into();
    plan.budgets.max_output_bytes = 2048;
    let policy = AdaptivePolicy {
        schema_version: 1,
        endpoint: "http://127.0.0.1:11434/v1/chat/completions".into(),
        model: "not-invoked".into(),
        max_proposals: 1,
        max_proposal_time_ms: 1000,
    };
    let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES).unwrap();
    let reference = artifacts.put(b"fixture evidence").unwrap();
    let snapshot = store
        .create_configured(
            plan.clone(),
            CampaignEvent::ConfigureAdaptive {
                manifest: reference.clone(),
                started_ms: now_ms().unwrap(),
                evidence_limit: 4_000_000_000,
                bundle_bytes: 1024,
                confirmation_dataset: None,
                policy,
                adapter_digest: artifact_digest(b"fixture adapter"),
            },
        )
        .unwrap();
    let owner = store.try_own(&plan.study_id).unwrap();
    let mut snapshot = store
        .apply(&owner, snapshot.revision(), StudyEvent::Begin)
        .unwrap();
    for (id, purpose, digest) in [
        ("baseline", Purpose::Baseline, plan.baseline_digest.clone()),
        (
            "proposal-0",
            Purpose::Proposal,
            artifact_digest(b"fixture request"),
        ),
    ] {
        let events = [
            CampaignEvent::ReserveScheduled {
                attempt_id: id.into(),
                candidate_digest: digest,
                purpose,
                now_ms: now_ms().unwrap(),
                bytes: crate::campaign::disk::TRIAL_CAPACITY,
                dataset_digest: plan.benchmark_digest.clone(),
            },
            CampaignEvent::LaunchIntent {
                attempt_id: id.into(),
                nonce: "fixture-only".into(),
                now_ms: now_ms().unwrap(),
            },
            CampaignEvent::Observed {
                attempt_id: id.into(),
                successful: purpose == Purpose::Baseline,
                unknown_effect: false,
                now_ms: now_ms().unwrap(),
                elapsed_ms: 1,
                artifacts: vec![reference.clone(); 32],
            },
        ];
        for entry in events {
            snapshot = store
                .apply(&owner, snapshot.revision(), event(entry))
                .unwrap();
        }
    }
    store
        .request_cancel(&plan.study_id, snapshot.revision())
        .unwrap();
    let report = finish(&root, &plan.study_id, &store, &owner, None).unwrap();
    assert_eq!(
        report["detail"],
        "bounded report; full attempt evidence remains in authoritative snapshot"
    );
    assert_eq!(report["adaptive"]["proposal_attempts"], 1);
    assert_eq!(report["adaptive"]["admitted_candidates"], 0);
    assert_eq!(report["adaptive"]["policy"]["model"], "not-invoked");
    assert_eq!(
        report["adaptive"]["model_server_work_completion"],
        "unmeasured"
    );
    assert_eq!(report["adaptive"]["real_model_qualified"], false);
    assert!(report["controller_model_calls"].is_null());
    assert!(serde_json::to_vec(&report).unwrap().len() <= 2048);
    assert_eq!(status(&root, &plan.study_id).unwrap()["report"], report);
}
