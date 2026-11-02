use async_trait::async_trait;
use ghost_core::{
    error::{Error, Result},
    ids::{JobId, TaskId},
    worker::{WorkerRequest, WorkerResult},
};
use ghost_engine::{
    slice::runner::SliceWorker,
    workflow::{
        final_budget::{BudgetedWorker, Ledger},
        FinalCorrectionLimits,
    },
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
};

const FP: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
fn limits(calls: u32) -> FinalCorrectionLimits {
    FinalCorrectionLimits {
        max_repairs: 1,
        max_worker_calls: calls,
        final_timeout_secs: 30,
    }
}
fn pair(n: u32) -> (JobId, TaskId) {
    let id = format!("00000000-0000-4000-8000-{n:012x}");
    (id.parse().unwrap(), id.parse().unwrap())
}
fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn put(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}
fn request(n: u32) -> WorkerRequest {
    let (job_id, task_id) = pair(n);
    WorkerRequest {
        job_id,
        task_id,
        workspace: "actual-workspace".into(),
        prompt: "actual-prompt".into(),
        runtime: ghost_core::worker::RuntimeId::OpenCode,
        model: None,
        permissions: Default::default(),
        budgets: Default::default(),
        env: Default::default(),
    }
}

#[test]
fn create_reopen_and_exact_cap_preserve_ordered_actual_ids() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    let mut ledger = Ledger::create_new(&path, FP, limits(2)).unwrap();
    let (job, task) = pair(1);
    ledger.reserve(job, task).unwrap();
    drop(ledger);
    let mut ledger = Ledger::open_existing(&path, FP, limits(2)).unwrap();
    let (other_job, other_task) = pair(2);
    // Uniqueness is the pair, not either component in isolation.
    ledger.reserve(other_job, task).unwrap();
    assert!(matches!(
        ledger.reserve(job, other_task),
        Err(Error::Configuration(_))
    ));
    let data = read(&path);
    assert_eq!(data["schema_version"], 1);
    assert_eq!(
        data["worker_calls"],
        json!([
            {"job_id": job, "task_id": task}, {"job_id": other_job, "task_id": task}
        ])
    );
    assert_eq!(ledger.status().worker_calls, 2);
    assert_eq!(ledger.status().remaining_worker_calls, 0);
}

#[test]
fn duplicate_reservation_has_no_refund_or_extra_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    let mut ledger = Ledger::create_new(&path, FP, limits(2)).unwrap();
    let (job, task) = pair(1);
    ledger.reserve(job, task).unwrap();
    let before = fs::read(&path).unwrap();
    assert!(ledger.reserve(job, task).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(ledger.status().remaining_worker_calls, 1);
}

#[test]
fn existing_foreign_file_is_never_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    fs::write(&path, b"foreign bytes").unwrap();
    assert!(Ledger::create_new(&path, FP, limits(1)).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"foreign bytes");
}

#[test]
fn supplied_identity_and_all_policy_caps_are_validated_before_creation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    for fingerprint in ["", "abc", &"A".repeat(64), &"g".repeat(64), &"0".repeat(65)] {
        assert!(Ledger::create_new(&path, fingerprint, limits(1)).is_err());
        assert!(!path.exists());
    }
    for policy in [
        limits(0),
        limits(65),
        FinalCorrectionLimits {
            max_repairs: 3,
            ..limits(1)
        },
        FinalCorrectionLimits {
            final_timeout_secs: 0,
            ..limits(1)
        },
        FinalCorrectionLimits {
            final_timeout_secs: 601,
            ..limits(1)
        },
    ] {
        assert!(Ledger::create_new(&path, FP, policy).is_err());
        assert!(!path.exists());
    }
    for policy in [
        limits(1),
        FinalCorrectionLimits {
            max_repairs: 2,
            max_worker_calls: 64,
            final_timeout_secs: 600,
        },
    ] {
        let file = dir.path().join(format!("{}.json", policy.max_worker_calls));
        Ledger::create_new(&file, FP, policy.clone()).unwrap();
        Ledger::open_existing(&file, FP, policy).unwrap();
    }
}

#[test]
fn reopen_requires_exact_fingerprint_and_every_limit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    Ledger::create_new(&path, FP, limits(2)).unwrap();
    assert!(Ledger::open_existing(&path, &"a".repeat(64), limits(2)).is_err());
    for policy in [
        limits(1),
        FinalCorrectionLimits {
            max_repairs: 0,
            ..limits(2)
        },
        FinalCorrectionLimits {
            final_timeout_secs: 31,
            ..limits(2)
        },
    ] {
        assert!(Ledger::open_existing(&path, FP, policy).is_err());
    }
}

#[test]
fn strict_disk_schema_refuses_corruption_duplicates_and_oversized_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    let mut ledger = Ledger::create_new(&path, FP, limits(2)).unwrap();
    let (job, task) = pair(1);
    ledger.reserve(job, task).unwrap();
    let valid = read(&path);
    let mut mutations = Vec::new();
    for field in ["schema_version", "fingerprint", "limits", "worker_calls"] {
        let mut value = valid.clone();
        value.as_object_mut().unwrap().remove(field);
        mutations.push(value);
    }
    for (pointer, value) in [
        ("/schema_version", json!(2)),
        ("/schema_version", json!(true)),
        ("/schema_version", json!(1.0)),
        ("/extra", json!(0)),
        ("/fingerprint", json!("a".repeat(64))),
        ("/worker_calls", json!(null)),
        ("/limits/max_worker_calls", json!(true)),
        ("/limits/max_worker_calls", json!(2.0)),
        ("/limits/max_repairs", json!(3)),
        ("/limits/final_timeout_secs", json!(601)),
        ("/limits/extra", json!(0)),
        ("/worker_calls/0/task_id", json!(false)),
        ("/worker_calls/0/extra", json!(0)),
    ] {
        let mut data = valid.clone();
        if pointer == "/extra" {
            data["extra"] = value;
        } else if pointer.ends_with("/extra") {
            if pointer.starts_with("/limits") {
                data["limits"]["extra"] = value;
            } else {
                data["worker_calls"][0]["extra"] = value;
            }
        } else {
            *data.pointer_mut(pointer).unwrap() = value;
        }
        mutations.push(data);
    }
    let mut duplicate = valid.clone();
    duplicate["worker_calls"] = json!([valid["worker_calls"][0], valid["worker_calls"][0]]);
    mutations.push(duplicate);
    let mut oversized = valid.clone();
    oversized["worker_calls"] = json!((1..=65)
        .map(|n| {
            let (job, task) = pair(n);
            json!({"job_id":job,"task_id":task})
        })
        .collect::<Vec<_>>());
    mutations.push(oversized);
    for value in mutations {
        put(&path, &value);
        assert!(
            Ledger::open_existing(&path, FP, limits(2)).is_err(),
            "accepted {value}"
        );
    }
    for bytes in [
        b"{".to_vec(),
        vec![b' '; 65_537],
        br#"{"schema_version":1,"schema_version":1}"#.to_vec(),
    ] {
        fs::write(&path, bytes).unwrap();
        assert!(Ledger::open_existing(&path, FP, limits(2)).is_err());
    }
}

#[test]
fn rollback_drift_and_missing_files_poison_live_objects_without_reconstruction() {
    for mode in ["rollback", "format", "missing", "corrupt", "foreign"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("calls.json");
        let mut ledger = Ledger::create_new(&path, FP, limits(3)).unwrap();
        let zero = fs::read(&path).unwrap();
        let (job, task) = pair(1);
        ledger.reserve(job, task).unwrap();
        let current = fs::read(&path).unwrap();
        match mode {
            "rollback" => fs::write(&path, &zero).unwrap(),
            "format" => fs::write(&path, serde_json::to_vec_pretty(&read(&path)).unwrap()).unwrap(),
            "missing" => fs::remove_file(&path).unwrap(),
            "corrupt" => fs::write(&path, b"bad").unwrap(),
            _ => {
                let mut data = read(&path);
                data["fingerprint"] = json!("a".repeat(64));
                put(&path, &data);
            }
        }
        let (job, task) = pair(2);
        assert!(ledger.reserve(job, task).is_err());
        assert!(ledger.status().poisoned);
        if mode == "missing" {
            assert!(!path.exists());
            assert!(Ledger::open_existing(&path, FP, limits(3)).is_err());
        }
        fs::write(&path, &current).unwrap();
        assert!(
            ledger.reserve(job, task).is_err(),
            "restored disk cleared poison"
        );
    }
    let dir = tempfile::tempdir().unwrap();
    assert!(Ledger::open_existing(&dir.path().join("absent.json"), FP, limits(1)).is_err());
}

fn fail_before(_: &Path, _: &[u8]) -> Result<()> {
    Err(std::io::Error::other("injected publication failure").into())
}
fn fail_after(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(path, bytes)?; // Simulate publication success with acknowledgement loss.
    Err(std::io::Error::other("injected acknowledgement loss").into())
}
#[test]
fn publication_faults_poison_even_when_disk_has_advanced() {
    for publisher in [fail_before as fn(&Path, &[u8]) -> Result<()>, fail_after] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("calls.json");
        Ledger::create_new(&path, FP, limits(2)).unwrap();
        let mut ledger =
            Ledger::open_existing_with_publisher(&path, FP, limits(2), publisher).unwrap();
        let (job, task) = pair(1);
        assert!(ledger.reserve(job, task).is_err());
        assert!(ledger.status().poisoned);
        let before = fs::read(&path).unwrap();
        let (job, task) = pair(2);
        assert!(ledger.reserve(job, task).is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}

#[path = "final_worker_budget_support/dispatch.rs"]
mod dispatch;

#[cfg(unix)]
#[test]
fn symlink_leaf_and_parent_are_rejected_without_touching_target() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target.json");
    Ledger::create_new(&target, FP, limits(1)).unwrap();
    let bytes = fs::read(&target).unwrap();
    let link = dir.path().join("linked.json");
    symlink(&target, &link).unwrap();
    assert!(Ledger::open_existing(&link, FP, limits(1)).is_err());
    assert!(Ledger::create_new(&link, FP, limits(1)).is_err());
    let linked_parent = dir.path().join("linked-parent");
    symlink(dir.path(), &linked_parent).unwrap();
    assert!(Ledger::open_existing(&linked_parent.join("target.json"), FP, limits(1)).is_err());
    assert!(Ledger::create_new(&linked_parent.join("new.json"), FP, limits(1)).is_err());
    assert!(!dir.path().join("new.json").exists());
    assert_eq!(fs::read(&target).unwrap(), bytes);
}
