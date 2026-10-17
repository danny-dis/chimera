mod support;
use ghost_research::adapters::file_store::FileStudyStore;
use ghost_research::campaign::{CampaignEvent, Purpose};
use ghost_research::program::{self, bundle::InitOptions, RunOptions};
use ghost_research::state::StudyEvent;
use std::path::{Path, PathBuf};
use std::process::Command;

fn initialize(root: &Path, id: &str) {
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    assert!(python.status.success());
    program::bundle::init(InitOptions {
        store: root.into(),
        study_id: id.into(),
        benchmark_root: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../research/context-selection"),
        python: String::from_utf8(python.stdout).unwrap().trim().into(),
        exploration_root: None,
        confirmation_root: None,
    })
    .unwrap();
}
fn unresolved(root: &Path, launched: bool, cancelled: bool) {
    let store = FileStudyStore::open(root, program::SNAPSHOT_BYTES).unwrap();
    let owner = store.try_own("old").unwrap();
    let mut snapshot = store.load("old").unwrap();
    snapshot = store
        .apply(&owner, snapshot.revision(), StudyEvent::Begin)
        .unwrap();
    let baseline = snapshot.plan().baseline_digest.clone();
    let dataset = snapshot.plan().benchmark_digest.clone();
    snapshot = store
        .apply(
            &owner,
            snapshot.revision(),
            StudyEvent::Campaign {
                event: CampaignEvent::ReserveScheduled {
                    attempt_id: "baseline".into(),
                    candidate_digest: baseline,
                    purpose: Purpose::Baseline,
                    now_ms: program::now_ms().unwrap(),
                    bytes: ghost_research::campaign::disk::TRIAL_CAPACITY,
                    dataset_digest: dataset,
                },
            },
        )
        .unwrap();
    if launched {
        snapshot = store
            .apply(
                &owner,
                snapshot.revision(),
                StudyEvent::Campaign {
                    event: CampaignEvent::LaunchIntent {
                        attempt_id: "baseline".into(),
                        nonce: "not-kill-authority".into(),
                        now_ms: program::now_ms().unwrap(),
                    },
                },
            )
            .unwrap();
    }
    if cancelled {
        store.cancel("old", snapshot.revision()).unwrap();
    }
}
async fn blocked(launched: bool, cancelled: bool) {
    let dir = tempfile::tempdir().unwrap();
    initialize(dir.path(), "old");
    initialize(dir.path(), "new");
    unresolved(dir.path(), launched, cancelled);
    let result = program::run(RunOptions {
        store: dir.path().into(),
        study_id: "new".into(),
        allow_trusted_local: true,
    })
    .await;
    assert!(
        result.is_err(),
        "a different study bypassed unresolved root history"
    );
    assert!(
        !dir.path().join("runs/new").exists(),
        "blocked study dispatched a process"
    );
    let value = program::status(dir.path(), "new").unwrap();
    assert_eq!(value["status"], "created");
}
#[tokio::test]
async fn launched_effect_blocks_a_different_study_after_owner_release() {
    blocked(true, false).await;
}
#[tokio::test]
async fn reserved_attempt_blocks_a_different_study_after_owner_release() {
    blocked(false, false).await;
}
#[tokio::test]
async fn terminal_cancel_does_not_clear_unresolved_root_history() {
    blocked(true, true).await;
}
#[test]
fn busy_init_does_not_publish_an_unconfigured_study() {
    let dir = tempfile::tempdir().unwrap();
    initialize(dir.path(), "owner");
    let store = FileStudyStore::open(dir.path(), program::SNAPSHOT_BYTES).unwrap();
    let _owner = store.try_own("owner").unwrap();
    let python = Command::new("python")
        .args(["-c", "import sys;print(sys.executable)"])
        .output()
        .unwrap();
    let result = program::bundle::init(InitOptions {
        store: dir.path().into(),
        study_id: "busy".into(),
        benchmark_root: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../research/context-selection"),
        python: String::from_utf8(python.stdout).unwrap().trim().into(),
        exploration_root: None,
        confirmation_root: None,
    });
    assert!(result.is_err());
    assert!(
        !dir.path().join("busy.json").exists(),
        "busy init left an unusable study"
    );
}

#[test]
fn legacy_pending_history_fences_other_studies_even_after_terminal_cancel() {
    for launched in [false, true] {
        for cancelled in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = FileStudyStore::open(dir.path(), program::SNAPSHOT_BYTES).unwrap();
            store.create(support::plan()).unwrap();
            let mut other = support::plan();
            other.study_id = "new".into();
            store.create(other).unwrap();
            let owner = store.try_own("study-1").unwrap();
            let mut snapshot = store.apply(&owner, 0, StudyEvent::Begin).unwrap();
            snapshot = store
                .apply(&owner, snapshot.revision(), support::baseline_prepare())
                .unwrap();
            if launched {
                snapshot = store
                    .apply(&owner, snapshot.revision(), support::launch("baseline-1"))
                    .unwrap();
            }
            if cancelled {
                store.cancel("study-1", snapshot.revision()).unwrap();
            }
            drop(owner);
            assert!(store.try_own("new").is_err(), "legacy pending attempt bypassed store fence: launched={launched}, cancelled={cancelled}");
        }
    }
}

#[cfg(windows)]
#[test]
fn windows_case_insensitive_record_extension_cannot_bypass_root_fencing() {
    let dir = tempfile::tempdir().unwrap();
    initialize(dir.path(), "old");
    initialize(dir.path(), "new");
    unresolved(dir.path(), true, false);
    std::fs::rename(dir.path().join("old.json"), dir.path().join("old.JSON")).unwrap();
    let store = FileStudyStore::open(dir.path(), program::SNAPSHOT_BYTES).unwrap();
    assert!(store.try_own("new").is_err());
}
