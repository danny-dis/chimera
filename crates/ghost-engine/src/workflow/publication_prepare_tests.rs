use super::*;
use ghost_core::acceptance::{
    AcceptanceContract, CriterionEvidence, CriterionResult, CriterionStatus,
};
use serde_json::json;
use std::{collections::BTreeMap, process::Command};

struct Fixture {
    journal: Journal,
    state: WorkflowState,
    plan: Plan,
    _dir: tempfile::TempDir,
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().into()
}

impl Fixture {
    async fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("pp").tempdir().unwrap();
        let root = dir.path();
        let repo = root.join("r");
        std::fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "-q"]);
        git(&repo, &["config", "user.name", "Fixture"]);
        git(&repo, &["config", "user.email", "fixture@example.invalid"]);
        git(&repo, &["config", "commit.gpgsign", "false"]);
        std::fs::write(repo.join("app.txt"), "fixture\n").unwrap();
        git(&repo, &["add", "app.txt"]);
        git(&repo, &["commit", "-qm", "fixture"]);
        let repo = repo.canonicalize().unwrap();
        let commit = git(&repo, &["rev-parse", "HEAD"]);
        let tree = git(&repo, &["rev-parse", "HEAD^{tree}"]);
        let spec = root.join("slice.md");
        std::fs::write(
            &spec,
            "# Spec: fixture\n## Goal\nFixture\n## Acceptance Criteria\n- [ ] app exists\n",
        )
        .unwrap();
        std::fs::write(root.join("slice.md.checks.json"), "{}").unwrap();
        let helper = root.join("trusted.py");
        std::fs::write(&helper, "never executed").unwrap();
        let pin = json!({"path":helper,"sha256":digest(b"never executed")});
        let manifest = root.join("plan.json");
        std::fs::write(&manifest, serde_json::to_vec(&json!({"schema_version":1,
            "nodes":[{"id":"app","depends_on":[],"spec":spec,"test_command":"true","owns":["app.txt"]}],
            "final_command":"true", "publication":{"program":pin,"script":pin,"args":[],"inputs":[],
            "target":"zoey-bots/fixture","ref_name":"refs/heads/main","timeout_secs":10}})).unwrap()).unwrap();
        let plan = Plan::load(&manifest).unwrap();
        let common = candidate::common(&repo).await.unwrap();
        let journal = Journal::open(&root.join("s"), &common).unwrap();
        let log = journal.root.join("app.jsonl");
        std::fs::write(&log, "retained fixture checkpoint").unwrap();
        let spec = crate::slice::specparse::parse(&spec).unwrap();
        let contract = AcceptanceContract::new(&spec, &commit, "fixture-v1").unwrap();
        let result = CriterionResult::new(
            "criterion-1",
            CriterionStatus::Passed,
            "fixture",
            vec![log.to_str().unwrap().into()],
        )
        .unwrap();
        let evidence = CriterionEvidence::new(&contract, &tree, vec![result]).unwrap();
        std::fs::write(
            log.with_extension("contract.json"),
            serde_json::to_vec(&contract).unwrap(),
        )
        .unwrap();
        std::fs::write(
            log.with_extension("acceptance.json"),
            serde_json::to_vec(&json!({"status":"passed","evidence":evidence})).unwrap(),
        )
        .unwrap();
        let final_log = journal.root.join("final.stdout");
        std::fs::write(&final_log, "original stdout").unwrap();
        std::fs::write(journal.root.join("final.stderr"), "original stderr").unwrap();
        let attempt = JobId::new();
        let state = WorkflowState {
            schema_version: 1,
            contract: serde_json::to_value(&plan).unwrap(),
            origin_repo: repo.clone(),
            base_commit: commit.clone(),
            current_repo: repo.clone(),
            current_commit: commit.clone(),
            nodes: BTreeMap::from([(
                "app".into(),
                NodeState::Accepted {
                    attempt,
                    commit: commit.clone(),
                    repo: repo.clone(),
                    run_log: log,
                },
            )]),
            final_state: NodeState::Accepted {
                attempt,
                commit,
                repo,
                run_log: final_log,
            },
            accepted: false,
            aborted: None,
        };
        journal.save(&state).unwrap();
        journal.begin_effect(attempt).unwrap();
        Self {
            journal,
            state,
            plan,
            _dir: dir,
        }
    }
    async fn prepare(&self) -> Result<(Prepared, Ledger)> {
        prepare_publication(&self.plan, &self.journal, &self.state).await
    }
    async fn load(&self) -> Result<(Prepared, Ledger)> {
        load_prepared_publication(&self.plan, &self.journal, &self.state).await
    }
    fn request_path(&self) -> PathBuf {
        self.journal.root.join("publication-request.json")
    }
    fn ledger_path(&self) -> PathBuf {
        self.journal.root.join("publication-state.json")
    }
}

#[tokio::test]
async fn prospective_pin_matches_real_save_without_prepare_effects() {
    let mut f = Fixture::new().await;
    let state_path = f.journal.root.join("state.json");
    let marker = candidate::common(&f.state.origin_repo)
        .await
        .unwrap()
        .join("ghost-workflow-pending.json");
    let original_state = std::fs::read(&state_path).unwrap();
    let original_marker = std::fs::read(&marker).unwrap();
    let (prepared, ledger) = f.prepare().await.unwrap();
    assert_eq!(ledger.outcome(), &Outcome::Pending);
    assert!(!f.state.accepted);
    assert_eq!(std::fs::read(&state_path).unwrap(), original_state);
    assert_eq!(std::fs::read(&marker).unwrap(), original_marker);
    assert_eq!(std::fs::read(prepared.path()).unwrap(), prepared.bytes());
    assert_eq!(prepared.fingerprint(), digest(prepared.bytes()));
    assert_eq!(
        prepared.request().source.tree,
        git(&f.state.current_repo, &["rev-parse", "HEAD^{tree}"])
    );
    assert_eq!(
        prepared
            .request()
            .attempt_dir
            .file_name()
            .unwrap()
            .to_str()
            .unwrap(),
        prepared.attempt().to_string()
    );
    assert_eq!(
        std::fs::read_dir(&prepared.request().attempt_dir)
            .unwrap()
            .count(),
        0
    );
    f.state.accepted = true;
    f.journal.save(&f.state).unwrap();
    assert_eq!(
        prepared.request().native_state,
        pin_bytes(
            prepared.request().native_state.path.clone(),
            &std::fs::read(&state_path).unwrap()
        )
    );
    let (loaded, _) = f.load().await.unwrap();
    assert_eq!(loaded.bytes(), prepared.bytes());
    assert_eq!(std::fs::read(&marker).unwrap(), original_marker);
}

#[tokio::test]
async fn same_request_reuse_and_orphan_recovery_preserve_bytes() {
    let f = Fixture::new().await;
    let (first, _) = f.prepare().await.unwrap();
    let ledger_bytes = fs::read(f.ledger_path()).unwrap();
    let (again, _) = f.prepare().await.unwrap();
    assert_eq!(again.bytes(), first.bytes());
    assert_eq!(again.attempt(), first.attempt());
    assert_eq!(fs::read(f.ledger_path()).unwrap(), ledger_bytes);
    fs::remove_file(f.ledger_path()).unwrap();
    let (recovered, ledger) = f.prepare().await.unwrap();
    assert_eq!(recovered.bytes(), first.bytes());
    assert_eq!(recovered.attempt(), first.attempt());
    assert_eq!(ledger.outcome(), &Outcome::Pending);
    assert_eq!(fs::read(f.ledger_path()).unwrap(), ledger_bytes);
}

#[tokio::test]
async fn changed_original_streams_refuse_without_repinning() {
    for stream in ["final.stdout", "final.stderr"] {
        for orphan in [false, true] {
            let f = Fixture::new().await;
            let (p, _) = f.prepare().await.unwrap();
            if orphan {
                fs::remove_file(f.ledger_path()).unwrap();
            }
            fs::write(f.journal.root.join(stream), "changed original stream").unwrap();
            assert!(f.prepare().await.is_err());
            assert_eq!(fs::read(f.request_path()).unwrap(), p.bytes());
            assert_eq!(f.ledger_path().exists(), !orphan);
        }
    }
}

#[tokio::test]
async fn changed_state_source_policy_and_checkpoints_refuse() {
    for mutation in ["state", "disk", "source", "policy", "checkpoint"] {
        let mut f = Fixture::new().await;
        let (p, _) = f.prepare().await.unwrap();
        fs::remove_file(f.ledger_path()).unwrap();
        match mutation {
            "state" => {
                if let NodeState::Accepted { attempt, .. } = &mut f.state.final_state {
                    *attempt = JobId::new();
                }
                f.journal.save(&f.state).unwrap();
            }
            "disk" => fs::write(f.journal.root.join("state.json"), "{}").unwrap(),
            "source" => {
                fs::write(f.state.current_repo.join("app.txt"), "changed").unwrap();
            }
            "policy" => {
                fs::write(&f.plan.publication.as_ref().unwrap().script.path, "changed").unwrap()
            }
            _ => {
                if let NodeState::Accepted { run_log, .. } = &f.state.nodes["app"] {
                    fs::write(run_log.with_extension("acceptance.json"), "{}").unwrap();
                }
            }
        }
        assert!(f.prepare().await.is_err(), "{mutation}");
        assert!(!f.ledger_path().exists());
        assert_eq!(fs::read(f.request_path()).unwrap(), p.bytes());
    }
}

#[tokio::test]
async fn fresh_admission_refuses_incomplete_aborted_and_unsupported_contracts() {
    for mutation in [
        "node",
        "final",
        "abort",
        "accepted",
        "extension",
        "ref",
        "target",
        "candidate-input",
    ] {
        let mut f = Fixture::new().await;
        match mutation {
            "node" => {
                f.state.nodes.insert("app".into(), NodeState::Pending);
            }
            "final" => f.state.final_state = NodeState::Pending,
            "abort" => f.state.aborted = Some("operator abort".into()),
            "accepted" => f.state.accepted = true,
            "extension" => {
                f.state.contract["execution"] = json!({"max_workers":3,"integration_checks":1})
            }
            _ => {
                let manifest = f._dir.path().join("plan.json");
                let mut value: serde_json::Value =
                    serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
                match mutation {
                    "ref" => value["publication"]["ref_name"] = json!("refs/heads/release"),
                    "target" => value["publication"]["target"] = json!("zoey-bots/_unsupported"),
                    _ => {
                        value["publication"]["script"] = json!({"path":f.state.current_repo.join("app.txt"),"sha256":digest(b"fixture\n")});
                    }
                }
                fs::write(&manifest, serde_json::to_vec(&value).unwrap()).unwrap();
                f.plan = Plan::load(&manifest).unwrap();
                f.state.contract = serde_json::to_value(&f.plan).unwrap();
            }
        }
        f.journal.save(&f.state).unwrap();
        assert!(f.prepare().await.is_err(), "{mutation}");
        assert!(!f.request_path().exists());
        assert!(!f.ledger_path().exists());
        assert!(!f.journal.root.join("publication-attempt").exists());
    }
}

#[tokio::test]
async fn two_worker_native_contract_is_preserved() {
    let mut f = Fixture::new().await;
    f.state.contract["execution"] = json!({"max_workers":2,"integration_checks":1});
    if let NodeState::Accepted { run_log, .. } = &f.state.nodes["app"] {
        fs::write(run_log, "{\"kind\":\"run_created\"}\n").unwrap();
        fs::write(
            run_log.with_extension("regression.txt"),
            "retained fixture regression",
        )
        .unwrap();
    }
    f.journal.save(&f.state).unwrap();
    let (p, _) = f.prepare().await.unwrap();
    f.state.accepted = true;
    f.journal.save(&f.state).unwrap();
    assert_eq!(
        p.request().native_state.sha256,
        digest(&fs::read(f.journal.root.join("state.json")).unwrap())
    );
    f.load().await.unwrap();
}

#[tokio::test]
async fn strict_wire_decode_rejects_each_object_boundary() {
    let f = Fixture::new().await;
    let (p, _) = f.prepare().await.unwrap();
    let original: serde_json::Value = serde_json::from_slice(p.bytes()).unwrap();
    let root_keys = [
        "schema_version",
        "source",
        "target",
        "ref_name",
        "attempt_dir",
        "readback_path",
        "native_state",
        "native_final_stdout",
        "native_final_stderr",
    ];
    for boundary in [
        "",
        "/source",
        "/native_state",
        "/native_final_stdout",
        "/native_final_stderr",
    ] {
        let keys: &[&str] = if boundary.is_empty() {
            &root_keys
        } else if boundary == "/source" {
            &["repo", "commit", "tree"]
        } else {
            &["path", "sha256", "byte_len"]
        };
        let object = original.pointer(boundary).unwrap();
        let array = json!(keys.iter().map(|k| object[*k].clone()).collect::<Vec<_>>());
        let mut malformed = original.clone();
        *malformed.pointer_mut(boundary).unwrap() = array.clone();
        let bytes = serde_json::to_vec(&malformed).unwrap();
        assert!(
            serde_json::from_slice::<Request>(&bytes).is_ok(),
            "populated Serde control {boundary}"
        );
        assert!(decode(&bytes).is_err(), "array {boundary}");
        let mut unknown = original.clone();
        unknown.pointer_mut(boundary).unwrap()["foreign"] = json!(true);
        assert!(
            decode(&serde_json::to_vec(&unknown).unwrap()).is_err(),
            "unknown {boundary}"
        );
        let fragment = serde_json::to_string(object).unwrap();
        let duplicate = format!(
            "{{{}:{},{}",
            serde_json::to_string(keys[0]).unwrap(),
            serde_json::to_string(&object[keys[0]]).unwrap(),
            &fragment[1..]
        );
        let raw = serde_json::to_string(&original)
            .unwrap()
            .replacen(&fragment, &duplicate, 1);
        assert!(decode(raw.as_bytes()).is_err(), "duplicate {boundary}");
        if !boundary.is_empty() {
            let key = &boundary[1..];
            for pair in [
                format!("\"{key}\":{array},\"{key}\":{fragment}"),
                format!("\"{key}\":{fragment},\"{key}\":{array}"),
            ] {
                let raw = serde_json::to_string(&original).unwrap().replacen(
                    &format!("\"{key}\":{fragment}"),
                    &pair,
                    1,
                );
                assert!(
                    decode(raw.as_bytes()).is_err(),
                    "mixed duplicate {boundary}"
                );
            }
        }
    }
    assert!(decode(&vec![b' '; 65537]).is_err());
}

#[tokio::test]
async fn foreign_corrupt_and_partial_metadata_are_preserved() {
    for mode in [
        "partial-request",
        "request-dir",
        "ledger-only",
        "attempt-only",
        "corrupt-ledger",
        "foreign-ledger",
        "occupied-attempt",
    ] {
        let f = Fixture::new().await;
        match mode {
            "partial-request" => fs::write(f.request_path(), "{").unwrap(),
            "request-dir" => fs::create_dir(f.request_path()).unwrap(),
            "ledger-only" => fs::write(f.ledger_path(), "foreign").unwrap(),
            "attempt-only" => fs::create_dir(f.journal.root.join("publication-attempt")).unwrap(),
            _ => {
                let (p, _) = f.prepare().await.unwrap();
                match mode {
                    "corrupt-ledger" => fs::write(f.ledger_path(), "{").unwrap(),
                    "foreign-ledger" => fs::write(f.ledger_path(),serde_json::to_vec(&json!({"schema_version":1,"fingerprint":"0".repeat(64),"outcome":{"status":"pending"}})).unwrap()).unwrap(),
                    _ => { fs::remove_file(f.ledger_path()).unwrap(); fs::write(p.request().attempt_dir.join("partial"), "uncertain").unwrap(); },
                }
            }
        }
        let before_request = fs::read(f.request_path()).ok();
        let before_ledger = fs::read(f.ledger_path()).ok();
        assert!(f.prepare().await.is_err(), "{mode}");
        assert_eq!(fs::read(f.request_path()).ok(), before_request);
        assert_eq!(fs::read(f.ledger_path()).ok(), before_ledger);
    }
}

#[tokio::test]
async fn accepted_load_missing_authority_never_creates() {
    for missing in ["both", "request", "ledger", "attempt"] {
        let mut f = Fixture::new().await;
        if missing != "both" {
            let (p, _) = f.prepare().await.unwrap();
            match missing {
                "request" => fs::remove_file(f.request_path()).unwrap(),
                "ledger" => fs::remove_file(f.ledger_path()).unwrap(),
                _ => fs::remove_dir(&p.request().attempt_dir).unwrap(),
            }
        }
        f.state.accepted = true;
        f.journal.save(&f.state).unwrap();
        let request = fs::read(f.request_path()).ok();
        let ledger = fs::read(f.ledger_path()).ok();
        assert!(f.load().await.is_err(), "{missing}");
        assert!(f.prepare().await.is_err());
        assert_eq!(fs::read(f.request_path()).ok(), request);
        assert_eq!(fs::read(f.ledger_path()).ok(), ledger);
    }
}

#[tokio::test]
async fn accepted_load_preserves_nonpending_outcomes() {
    for outcome in ["running", "unknown", "accepted", "foreign-attempt"] {
        let mut f = Fixture::new().await;
        let (p, mut ledger) = f.prepare().await.unwrap();
        let attempt = if outcome == "foreign-attempt" {
            JobId::new()
        } else {
            p.attempt()
        };
        ledger.begin(attempt).unwrap();
        if outcome == "unknown" {
            ledger.unknown(attempt, "uncertain").unwrap();
        }
        if outcome == "accepted" {
            let path = f.journal.root.join("receipt.json");
            fs::write(&path, "{}").unwrap();
            ledger.accept(attempt, pin_bytes(path, b"{}")).unwrap();
        }
        let original = fs::read(f.ledger_path()).unwrap();
        assert!(f.prepare().await.is_err());
        f.state.accepted = true;
        f.journal.save(&f.state).unwrap();
        let loaded = f.load().await;
        assert_eq!(loaded.is_ok(), outcome != "foreign-attempt");
        assert_eq!(fs::read(f.ledger_path()).unwrap(), original);
    }
}

#[tokio::test]
async fn request_path_and_source_redirection_refuse() {
    for field in [
        "attempt_dir",
        "readback_path",
        "native_state",
        "native_final_stdout",
        "source",
    ] {
        let f = Fixture::new().await;
        let (p, _) = f.prepare().await.unwrap();
        fs::remove_file(f.ledger_path()).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(p.bytes()).unwrap();
        match field {
            "attempt_dir" => {
                value[field] = json!(wire_path(&f.journal.root).unwrap().join("other"))
            }
            "readback_path" => value[field] = json!(p.request().attempt_dir.join("other.json")),
            "native_state" | "native_final_stdout" => {
                value[field]["path"] = json!(wire_path(&f.journal.root).unwrap().join("alias"))
            }
            _ => value[field]["tree"] = json!("0".repeat(40)),
        }
        let bytes = serde_json::to_vec(&value).unwrap();
        fs::write(f.request_path(), &bytes).unwrap();
        assert!(f.prepare().await.is_err(), "{field}");
        assert_eq!(fs::read(f.request_path()).unwrap(), bytes);
        assert!(!f.ledger_path().exists());
    }
}

#[tokio::test]
async fn unsafe_paths_and_redirected_metadata_refuse() {
    for path in [
        r"\\server\share\a",
        r"\\?\C:\a",
        r"\\.\C:\a",
        r"C:\a\..\b",
        r"C:\a\NUL.txt",
        r"C:\a\b:stream",
        r"C:\a\trail.",
    ] {
        assert!(ordinary(Path::new(path)).is_err(), "{path}");
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        assert!(wire_path(Path::new(&std::ffi::OsString::from_wide(&[
            67, 58, 92, 0xd800
        ])))
        .is_err());
        let f = Fixture::new().await;
        let (p, _) = f.prepare().await.unwrap();
        fs::remove_file(f.ledger_path()).unwrap();
        fs::remove_dir(&p.request().attempt_dir).unwrap();
        let target = f._dir.path().join("redirect");
        fs::create_dir(&target).unwrap();
        let status = Command::new("cmd.exe")
            .args(["/D", "/C", "mklink", "/J"])
            .arg(&p.request().attempt_dir)
            .arg(&target)
            .output()
            .unwrap();
        assert!(
            status.status.success(),
            "junction fixture setup: {}",
            String::from_utf8_lossy(&status.stderr)
        );
        let refused = f.prepare().await.is_err();
        fs::remove_dir(&p.request().attempt_dir).unwrap();
        assert!(refused);
        assert!(!f.ledger_path().exists());
    }
}

#[cfg(windows)]
#[path = "publication_controller_fault_tests.rs"]
mod controller_faults;
