//! Synthetic local crash boundaries, not live GitHub or model qualification.
use super::*;
use crate::workflow::{journal, publication_controller as controller};

async fn publisher_fixture() -> Fixture {
    let mut f = Fixture::new().await;
    let root = f._dir.path();
    let script = root.join("trusted.py");
    let bytes = format!(
        "MODE = 'good'\n{}",
        include_str!("../../tests/fixtures/native_publication_fixture.py")
    );
    fs::write(&script, bytes.as_bytes()).unwrap();
    let program = Path::new(
        "C:/Users/pc/AppData/Roaming/uv/python/cpython-3.11.15-windows-x86_64-none/python.exe",
    );
    let manifest = root.join("plan.json");
    let mut value: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    value["publication"]["program"] =
        json!({"path":program,"sha256":digest(&fs::read(program).unwrap())});
    value["publication"]["script"] = json!({"path":script,"sha256":digest(bytes.as_bytes())});
    fs::write(&manifest, serde_json::to_vec(&value).unwrap()).unwrap();
    f.plan = Plan::load(&manifest).unwrap();
    f.state.contract = serde_json::to_value(&f.plan).unwrap();
    f.journal.save(&f.state).unwrap();
    f
}

async fn marker_path(f: &Fixture) -> PathBuf {
    candidate::common(&f.state.origin_repo)
        .await
        .unwrap()
        .join("ghost-workflow-pending.json")
}

fn assert_no_helper(prepared: &Prepared) {
    for name in [
        "helper.stdout",
        "helper.stderr",
        "helper.capture.json",
        "published.once",
    ] {
        assert!(
            !prepared.request().attempt_dir.join(name).exists(),
            "{name}"
        );
    }
    assert_eq!(
        fs::read_dir(&prepared.request().attempt_dir)
            .unwrap()
            .count(),
        0
    );
}

#[tokio::test]
async fn pending_resume_reuses_request_before_and_after_app_acceptance() {
    for (accepted, orphan) in [(false, false), (true, false), (false, true)] {
        let mut f = publisher_fixture().await;
        let (prepared, ledger) = f.prepare().await.unwrap();
        assert_eq!(ledger.outcome(), &Outcome::Pending);
        assert_no_helper(&prepared);
        let marker = marker_path(&f).await;
        let original_marker = fs::read(&marker).unwrap();
        if orphan {
            fs::remove_file(f.ledger_path()).unwrap();
        }
        if accepted {
            f.state.accepted = true;
            f.journal.save(&f.state).unwrap();
        }
        assert_eq!(fs::read(&marker).unwrap(), original_marker);
        controller::complete(&f.plan, &f.journal, &mut f.state)
            .await
            .unwrap();
        assert!(f.journal.load().unwrap().unwrap().accepted);
        let (resumed, ledger) = f.load().await.unwrap();
        assert_eq!(resumed.bytes(), prepared.bytes());
        assert_eq!(resumed.attempt(), prepared.attempt());
        assert_eq!(fs::read(f.request_path()).unwrap(), prepared.bytes());
        assert!(matches!(ledger.outcome(), Outcome::Accepted { attempt, .. }
            if *attempt == prepared.attempt()));
        assert!(prepared
            .request()
            .attempt_dir
            .join("published.once")
            .is_file());
        assert!(!marker.exists());
    }
}

#[tokio::test]
async fn accepted_app_missing_ledger_refuses_without_recreation() {
    let mut f = publisher_fixture().await;
    let (prepared, _) = f.prepare().await.unwrap();
    f.state.accepted = true;
    f.journal.save(&f.state).unwrap();
    fs::remove_file(f.ledger_path()).unwrap();
    let marker = marker_path(&f).await;
    let original_marker = fs::read(&marker).unwrap();
    assert!(controller::complete(&f.plan, &f.journal, &mut f.state)
        .await
        .is_err());
    assert!(!f.ledger_path().exists());
    assert_eq!(fs::read(f.request_path()).unwrap(), prepared.bytes());
    assert_eq!(fs::read(marker).unwrap(), original_marker);
    assert!(f.journal.load().unwrap().unwrap().accepted);
    assert_no_helper(&prepared);
}

#[tokio::test]
async fn running_resume_becomes_unknown_without_effect_replay_or_marker_release() {
    for effect_started in [false, true] {
        let mut f = publisher_fixture().await;
        let (prepared, mut ledger) = f.prepare().await.unwrap();
        f.state.accepted = true;
        f.journal.save(&f.state).unwrap();
        f.journal.checkpoint(&f.state).unwrap();
        let marker = marker_path(&f).await;
        assert!(!marker.exists());
        ledger.begin(prepared.attempt()).unwrap();
        if effect_started {
            f.journal.begin_effect(prepared.attempt()).unwrap();
        }
        let original_marker = fs::read(&marker).ok();
        assert_no_helper(&prepared);
        assert!(controller::complete(&f.plan, &f.journal, &mut f.state)
            .await
            .is_err());
        let (_, recovered) = f.load().await.unwrap();
        assert!(
            matches!(recovered.outcome(), Outcome::Unknown { attempt, .. }
            if *attempt == prepared.attempt())
        );
        let unknown = fs::read(f.ledger_path()).unwrap();
        assert_eq!(fs::read(&marker).ok(), original_marker);
        assert!(controller::complete(&f.plan, &f.journal, &mut f.state)
            .await
            .is_err());
        assert_eq!(fs::read(f.ledger_path()).unwrap(), unknown);
        assert_eq!(fs::read(&marker).ok(), original_marker);
        assert_eq!(fs::read(f.request_path()).unwrap(), prepared.bytes());
        assert_no_helper(&prepared);
    }
}

#[tokio::test]
async fn pending_foreign_same_root_marker_preserves_pending_and_fence() {
    let mut f = publisher_fixture().await;
    let (prepared, _) = f.prepare().await.unwrap();
    f.state.accepted = true;
    f.journal.save(&f.state).unwrap();
    f.journal.checkpoint(&f.state).unwrap();
    let foreign_attempt = JobId::new();
    assert_ne!(foreign_attempt, prepared.attempt());
    f.journal.begin_effect(foreign_attempt).unwrap();
    let marker = marker_path(&f).await;
    let original_marker = fs::read(&marker).unwrap();
    let pending = fs::read(f.ledger_path()).unwrap();
    assert!(controller::complete(&f.plan, &f.journal, &mut f.state)
        .await
        .is_err());
    assert_eq!(f.load().await.unwrap().1.outcome(), &Outcome::Pending);
    assert_eq!(fs::read(f.ledger_path()).unwrap(), pending);
    assert_eq!(fs::read(marker).unwrap(), original_marker);
    assert_eq!(fs::read(f.request_path()).unwrap(), prepared.bytes());
    assert_no_helper(&prepared);
}

#[cfg(windows)]
#[tokio::test]
async fn app_save_failure_after_prepare_retains_pending_without_dispatch() {
    let mut f = publisher_fixture().await;
    let (prepared, _) = f.prepare().await.unwrap();
    assert_no_helper(&prepared);
    let state_path = f.journal.root.join("state.json");
    let original_state = fs::read(&state_path).unwrap();
    let marker = marker_path(&f).await;
    let original_marker = fs::read(&marker).unwrap();
    let pending = fs::read(f.ledger_path()).unwrap();
    let permissions = fs::metadata(&state_path).unwrap().permissions();
    let mut readonly = permissions.clone();
    readonly.set_readonly(true);
    fs::set_permissions(&state_path, readonly).unwrap();
    let result = controller::complete(&f.plan, &f.journal, &mut f.state).await;
    fs::set_permissions(&state_path, permissions).unwrap();
    assert!(matches!(result, Err(Error::Io(_))), "{result:?}");
    assert!(
        f.state.accepted,
        "controller reached its real application save"
    );
    assert!(!f.journal.load().unwrap().unwrap().accepted);
    assert_eq!(fs::read(state_path).unwrap(), original_state);
    assert_eq!(fs::read(marker).unwrap(), original_marker);
    let ledger = Ledger::open_existing(
        &f.ledger_path(),
        prepared.fingerprint(),
        journal::atomic_write,
    )
    .unwrap();
    assert_eq!(ledger.outcome(), &Outcome::Pending);
    assert_eq!(fs::read(f.ledger_path()).unwrap(), pending);
    assert_eq!(fs::read(f.request_path()).unwrap(), prepared.bytes());
    assert_no_helper(&prepared);
}

#[tokio::test]
async fn accepted_ack_loss_recovers_by_verify_only_and_clears_exact_marker() {
    let mut f = publisher_fixture().await;
    let (prepared, _) = f.prepare().await.unwrap();
    assert_no_helper(&prepared);
    f.state.accepted = true;
    f.journal.save(&f.state).unwrap();
    let mut ledger =
        Ledger::open_existing(&f.ledger_path(), prepared.fingerprint(), lose_accepted_ack).unwrap();
    assert!(
        controller::publish(&f.plan, &f.journal, &f.state, &prepared, &mut ledger)
            .await
            .is_err()
    );
    assert_eq!(
        ledger.outcome(),
        &Outcome::Running {
            attempt: prepared.attempt()
        }
    );
    assert!(ledger.ensure_unchanged().is_err());
    let marker = marker_path(&f).await;
    let original_marker = fs::read(&marker).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&original_marker).unwrap();
    assert_eq!(value["state_dir"], json!(f.journal.root));
    assert_eq!(value["attempt"], json!(prepared.attempt()));
    assert!(value.get("siblings").is_none_or(|s| s == &json!([])));
    let (_, accepted) = f.load().await.unwrap();
    assert!(
        matches!(accepted.outcome(), Outcome::Accepted { attempt, .. }
        if *attempt == prepared.attempt())
    );
    let attempt_dir = &prepared.request().attempt_dir;
    assert!(attempt_dir.join("published.once").is_file());
    assert!(attempt_dir.join("qualification.json").is_file());
    let paths = [
        f.request_path(),
        f.ledger_path(),
        f.journal.root.join("state.json"),
        f.journal.root.join("final.stdout"),
        f.journal.root.join("final.stderr"),
        f.journal.root.join("publication-receipt.json"),
        attempt_dir.join("published.once"),
        attempt_dir.join("qualification.json"),
        attempt_dir.join("helper.stdout"),
        attempt_dir.join("helper.stderr"),
        attempt_dir.join("helper.capture.json"),
        prepared.request().readback_path.clone(),
    ];
    let original: Vec<_> = paths.iter().map(|p| fs::read(p).unwrap()).collect();
    assert!(ledger
        .unknown(prepared.attempt(), "must not overwrite Accepted")
        .is_err());
    assert_eq!(fs::read(f.ledger_path()).unwrap(), original[1]);
    assert_eq!(fs::read(&marker).unwrap(), original_marker);
    for _ in 0..2 {
        controller::complete(&f.plan, &f.journal, &mut f.state)
            .await
            .unwrap();
        assert!(!marker.exists());
        let after: Vec<_> = paths.iter().map(|p| fs::read(p).unwrap()).collect();
        assert_eq!(
            after, original,
            "accepted recovery changed original evidence"
        );
        let (loaded, ledger) = f.load().await.unwrap();
        assert_eq!(loaded.bytes(), prepared.bytes());
        assert_eq!(loaded.attempt(), prepared.attempt());
        assert!(matches!(ledger.outcome(), Outcome::Accepted { attempt, .. }
            if *attempt == prepared.attempt()));
    }
}

fn lose_accepted_ack(path: &Path, bytes: &[u8]) -> Result<()> {
    journal::atomic_write(path, bytes)?;
    let value: serde_json::Value = serde_json::from_slice(bytes)?;
    if value["outcome"]["status"] == "accepted" {
        return Err(Error::Execution(
            "injected accepted acknowledgement loss".into(),
        ));
    }
    Ok(())
}
