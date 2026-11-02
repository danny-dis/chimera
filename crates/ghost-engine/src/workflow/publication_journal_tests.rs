use super::super::publication_ledger::{FilePin, Ledger};
use super::{atomic_write, EffectMarker, Journal, NodeState, WorkflowState};
use ghost_core::ids::JobId;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;

const FP: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

struct Fixture {
    journal: Journal,
    _dir: tempfile::TempDir,
    attempt: JobId,
}

impl Fixture {
    fn new(status: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let common = dir.path().join("common");
        fs::create_dir(&common).unwrap();
        let journal = Journal::open(&dir.path().join("state"), &common).unwrap();
        let attempt = JobId::new();
        journal.begin_effect(attempt).unwrap();
        let path = journal.root.join("publication-state.json");
        let mut ledger = Ledger::create_new(&path, FP, atomic_write).unwrap();
        if status != "pending" {
            ledger.begin(attempt).unwrap();
        }
        if status == "accepted" {
            // Native unit metadata, not GitHub or application acceptance.
            let bytes = b"native unit receipt";
            let path = journal.root.join("receipt.json");
            fs::write(&path, bytes).unwrap();
            ledger
                .accept(
                    attempt,
                    FilePin {
                        path,
                        sha256: format!("{:x}", Sha256::digest(bytes)),
                        byte_len: bytes.len() as u64,
                    },
                )
                .unwrap();
        } else if status == "unknown" {
            ledger.unknown(attempt, "unresolved publication").unwrap();
        }
        Self {
            journal,
            _dir: dir,
            attempt,
        }
    }

    fn refuse(&self, fingerprint: &str, attempt: JobId) {
        let paths = [
            self.journal.marker.clone(),
            self.journal.root.join("publication-state.json"),
            self.journal.root.join("receipt.json"),
            self.journal.root.join("state.json"),
        ];
        let before: Vec<_> = paths.iter().map(fs::read).map(|r| r.ok()).collect();
        assert!(self
            .journal
            .checkpoint_publication(fingerprint, attempt)
            .is_err());
        let after: Vec<_> = paths.iter().map(fs::read).map(|r| r.ok()).collect();
        assert_eq!(before, after, "completion modified evidence on refusal");
    }

    fn marker(&self, value: &Value) {
        fs::write(&self.journal.marker, serde_json::to_vec(value).unwrap()).unwrap();
    }

    fn marker_value(&self) -> Value {
        serde_json::from_slice(&fs::read(&self.journal.marker).unwrap()).unwrap()
    }
}

#[test]
fn accepted_exact_marker_clears_and_missing_marker_is_idempotent() {
    let f = Fixture::new("accepted");
    let path = f.journal.root.join("publication-state.json");
    let ledger = fs::read(&path).unwrap();
    f.journal.checkpoint_publication(FP, f.attempt).unwrap();
    assert!(!f.journal.marker.exists());
    f.journal.checkpoint_publication(FP, f.attempt).unwrap();
    assert_eq!(fs::read(path).unwrap(), ledger);
}

macro_rules! nonaccepted {
    ($name:ident, $status:literal) => {
        #[test]
        fn $name() {
            let f = Fixture::new($status);
            f.refuse(FP, f.attempt);
            fs::remove_file(&f.journal.marker).unwrap();
            f.refuse(FP, f.attempt);
        }
    };
}
nonaccepted!(
    pending_preserves_fence_and_is_not_absent_marker_success,
    "pending"
);
nonaccepted!(
    running_preserves_fence_and_is_not_absent_marker_success,
    "running"
);
nonaccepted!(
    unknown_preserves_fence_and_is_not_absent_marker_success,
    "unknown"
);

#[test]
fn accepted_ledger_requires_expected_fingerprint_and_attempt_even_without_marker() {
    let f = Fixture::new("accepted");
    for marker_present in [true, false] {
        if !marker_present {
            fs::remove_file(&f.journal.marker).unwrap();
        }
        f.refuse(&"a".repeat(64), f.attempt);
        f.refuse("sha256:invalid", f.attempt);
        f.refuse(FP, JobId::new());
    }
}

#[test]
fn missing_corrupt_or_changed_ledger_never_repairs_or_releases() {
    for mode in ["missing", "corrupt", "binding", "outcome", "attempt"] {
        let f = Fixture::new("accepted");
        let path = f.journal.root.join("publication-state.json");
        let loaded = Ledger::open_existing(&path, FP, atomic_write).unwrap();
        let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        match mode {
            "missing" => fs::remove_file(&path).unwrap(),
            "corrupt" => fs::write(&path, b"not JSON").unwrap(),
            _ => {
                match mode {
                    "binding" => value["fingerprint"] = json!("a".repeat(64)),
                    "outcome" => value["outcome"] = json!({"status":"pending"}),
                    _ => value["outcome"]["attempt"] = json!(JobId::new()),
                }
                fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
        }
        assert!(loaded.ensure_unchanged().is_err(), "{mode}");
        f.refuse(FP, f.attempt);
        fs::remove_file(&f.journal.marker).unwrap();
        f.refuse(FP, f.attempt);
    }
}

#[test]
fn accepted_receipt_missing_hash_size_and_location_drift_preserve_fence() {
    for mode in ["missing", "hash", "size", "location"] {
        let f = Fixture::new("accepted");
        let receipt = f.journal.root.join("receipt.json");
        match mode {
            "missing" => fs::remove_file(receipt).unwrap(),
            "hash" => fs::write(receipt, b"native bad receipt!").unwrap(),
            "size" => fs::write(receipt, b"short").unwrap(),
            _ => {
                let outside = f._dir.path().join("foreign-receipt.json");
                fs::write(&outside, fs::read(receipt).unwrap()).unwrap();
                let path = f.journal.root.join("publication-state.json");
                let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                value["outcome"]["receipt"]["path"] = json!(outside);
                fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
        }
        f.refuse(FP, f.attempt);
        fs::remove_file(&f.journal.marker).unwrap();
        f.refuse(FP, f.attempt);
    }
}

#[test]
fn newer_or_foreign_or_wave_marker_is_not_concluded_by_old_acceptance() {
    let f = Fixture::new("accepted");
    let valid = f.marker_value();
    for (field, value) in [
        ("attempt", json!(JobId::new())),
        ("state_dir", json!(f.journal.root.join("foreign"))),
        ("siblings", json!([JobId::new()])),
        ("siblings", json!([f.attempt])),
    ] {
        let mut marker = valid.clone();
        marker[field] = value;
        f.marker(&marker);
        f.refuse(FP, f.attempt);
    }
}

#[test]
fn explicit_empty_siblings_is_an_exact_single_attempt_marker() {
    let f = Fixture::new("accepted");
    let mut value = f.marker_value();
    value["siblings"] = json!([]);
    f.marker(&value);
    f.journal.checkpoint_publication(FP, f.attempt).unwrap();
    assert!(!f.journal.marker.exists());
}

#[test]
fn marker_requires_bounded_original_object_bytes_with_strict_fields() {
    let f = Fixture::new("accepted");
    let valid = f.marker_value();
    let mut cases = vec![b"bad JSON".to_vec(), vec![b' '; 65_537]];
    for value in [
        json!(null),
        json!(true),
        json!(0),
        json!("object"),
        json!([]),
        json!([valid["state_dir"], valid["attempt"], []]),
    ] {
        cases.push(serde_json::to_vec(&value).unwrap());
    }
    for (field, wrong) in [
        ("state_dir", json!(null)),
        ("attempt", json!("bad")),
        ("siblings", json!(null)),
        ("siblings", json!([[]])),
        ("extra", json!(0)),
    ] {
        let mut value = valid.clone();
        value[field] = wrong;
        cases.push(serde_json::to_vec(&value).unwrap());
    }
    for field in ["state_dir", "attempt"] {
        let mut value = valid.clone();
        value.as_object_mut().unwrap().remove(field);
        cases.push(serde_json::to_vec(&value).unwrap());
    }
    let mut with_siblings = valid.clone();
    with_siblings["siblings"] = json!([]);
    for (key, value) in with_siblings.as_object().unwrap() {
        let member = format!("{}:{value}", json!(key));
        for other in [value.clone(), json!([value])] {
            let duplicate = format!("{}:{other}", json!(key));
            for replacement in [
                format!("{member},{duplicate}"),
                format!("{duplicate},{member}"),
            ] {
                let raw = with_siblings.to_string().replacen(&member, &replacement, 1);
                assert_ne!(raw, with_siblings.to_string());
                cases.push(raw.into_bytes());
            }
        }
    }
    for bytes in cases {
        fs::write(&f.journal.marker, bytes).unwrap();
        f.refuse(FP, f.attempt);
    }
}

fn app_state(f: &Fixture, attempt: JobId, final_node: bool) -> WorkflowState {
    let accepted = NodeState::Accepted {
        attempt,
        commit: "native-unit-commit".into(),
        repo: f.journal.root.clone(),
        run_log: f.journal.root.join("native-unit-log"),
    };
    WorkflowState {
        schema_version: 1,
        contract: json!({}),
        origin_repo: f.journal.root.clone(),
        base_commit: "native-unit-base".into(),
        current_repo: f.journal.root.clone(),
        current_commit: "native-unit-commit".into(),
        nodes: if final_node {
            BTreeMap::new()
        } else {
            BTreeMap::from([("app".into(), accepted.clone())])
        },
        final_state: if final_node {
            accepted
        } else {
            NodeState::Pending
        },
        accepted: final_node,
        aborted: None,
    }
}

#[test]
fn ordinary_checkpoint_still_clears_accepted_app_and_final_without_ledger() {
    for final_node in [false, true] {
        let f = Fixture::new("pending");
        fs::remove_file(f.journal.root.join("publication-state.json")).unwrap();
        f.journal
            .checkpoint(&app_state(&f, f.attempt, final_node))
            .unwrap();
        assert!(!f.journal.marker.exists());
    }
}

#[test]
fn ordinary_checkpoint_does_not_use_accepted_publication_to_forgive_wrong_attempt() {
    let f = Fixture::new("accepted");
    let marker = fs::read(&f.journal.marker).unwrap();
    let ledger = fs::read(f.journal.root.join("publication-state.json")).unwrap();
    for final_node in [false, true] {
        assert!(f
            .journal
            .checkpoint(&app_state(&f, JobId::new(), final_node))
            .is_err());
        assert_eq!(fs::read(&f.journal.marker).unwrap(), marker);
        assert_eq!(
            fs::read(f.journal.root.join("publication-state.json")).unwrap(),
            ledger
        );
    }
    let decoded: EffectMarker = serde_json::from_slice(&marker).unwrap();
    assert_eq!(decoded.attempt, f.attempt);
    assert_eq!(decoded.state_dir, f.journal.root);
}
