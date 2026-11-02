#[allow(dead_code)]
#[path = "../src/workflow/journal.rs"]
mod journal;
#[path = "../src/workflow/publication_ledger.rs"]
mod publication_ledger;

use ghost_core::{error::Result, ids::JobId};
use journal::atomic_write as publish;
use publication_ledger::{FilePin, Ledger, Outcome};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn pin(path: &Path, bytes: &[u8]) -> FilePin {
    fs::write(path, bytes).unwrap();
    FilePin {
        path: path.into(),
        sha256: format!("{:x}", Sha256::digest(bytes)),
        byte_len: bytes.len() as u64,
    }
}
fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn put(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}

#[test]
fn accepted_pin_survives_reopen_without_replay() {
    let (dir, path, mut ledger, attempt) = fixture(false);
    let receipt = pin(&dir.path().join("receipt.json"), b"independent evidence");
    assert!(ledger.accept(attempt, receipt.clone()).is_err());
    ledger.begin(attempt).unwrap();
    assert!(ledger.accept(JobId::new(), receipt.clone()).is_err());
    ledger.accept(attempt, receipt.clone()).unwrap();
    ledger.ensure_unchanged().unwrap();
    let mut restored = Ledger::open_existing(&path, FP, publish).unwrap();
    assert_eq!(
        restored.outcome(),
        &Outcome::Accepted {
            attempt,
            receipt: receipt.clone()
        }
    );
    assert!(restored.begin(attempt).is_err());
    assert!(restored.accept(attempt, receipt).is_err());
    assert!(restored.unknown(attempt, "retry").is_err());
    assert_eq!(read(&path)["schema_version"], 1);
    assert_eq!(read(&path)["fingerprint"], FP);
}

const FP: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn fixture(running: bool) -> (tempfile::TempDir, PathBuf, Ledger, JobId) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("publication-state.json");
    let mut ledger = Ledger::create_new(&path, FP, publish).unwrap();
    let attempt = JobId::new();
    if running {
        ledger.begin(attempt).unwrap();
    }
    (dir, path, ledger, attempt)
}

#[test]
fn populated_arrays_are_refused_at_every_ledger_object_boundary() {
    let mut accepted = Vec::new();
    for state in ["pending", "running", "unknown", "accepted"] {
        let (dir, path, mut ledger, attempt) = fixture(state != "pending");
        if state == "unknown" {
            ledger.unknown(attempt, "uncertain").unwrap();
        } else if state == "accepted" {
            let receipt = pin(&dir.path().join("receipt"), b"evidence");
            ledger.accept(attempt, receipt).unwrap();
        }
        let valid = read(&path);
        assert!(valid.is_object());
        assert!(valid["outcome"].is_object());
        assert_eq!(valid["outcome"]["status"], state);
        if state == "accepted" {
            assert!(valid["outcome"]["receipt"].is_object());
        }
        let outcome = &valid["outcome"];
        let positional = match state {
            "pending" => json!([state]),
            "running" => json!([state, outcome["attempt"]]),
            "unknown" => json!([state, outcome["attempt"], outcome["reason"]]),
            _ => json!([state, outcome["attempt"], outcome["receipt"]]),
        };
        let mut nested = valid.clone();
        nested["outcome"] = positional;
        let mut cases = vec![("root", json!([1, FP, outcome])), ("outcome", nested)];
        if state == "accepted" {
            let mut nested = valid.clone();
            let receipt = &outcome["receipt"];
            nested["outcome"]["receipt"] =
                json!([receipt["path"], receipt["sha256"], receipt["byte_len"]]);
            cases.push(("receipt", nested));
        }
        for (boundary, value) in cases {
            put(&path, &valid);
            let loaded = Ledger::open_existing(&path, FP, publish).unwrap();
            assert_eq!(loaded.outcome(), ledger.outcome());
            loaded.ensure_unchanged().unwrap();
            let original = fs::read(&path).unwrap();
            put(&path, &value);
            let bytes = fs::read(&path).unwrap();
            let admitted = Ledger::open_existing(&path, FP, publish).is_ok();
            println!("array probe {state}/{boundary}: accepted={admitted}");
            if admitted {
                accepted.push(format!("{state}/{boundary}"));
            }
            assert!(loaded.ensure_unchanged().is_err());
            assert!(Ledger::create_new(&path, FP, publish).is_err());
            assert_eq!(fs::read(&path).unwrap(), bytes);
            fs::write(&path, original).unwrap();
            assert!(loaded.ensure_unchanged().is_err());
        }
    }
    assert!(
        accepted.is_empty(),
        "accepted populated arrays: {accepted:?}"
    );
}

#[test]
fn object_shape_checks_preserve_duplicate_and_wrong_type_refusal() {
    let (dir, path, mut ledger, attempt) = fixture(true);
    let receipt = pin(&dir.path().join("receipt"), b"evidence");
    ledger.accept(attempt, receipt).unwrap();
    let valid = read(&path);
    let original = fs::read(&path).unwrap();
    let refuse = |bytes: &[u8]| {
        fs::write(&path, &original).unwrap();
        let loaded = Ledger::open_existing(&path, FP, publish).unwrap();
        fs::write(&path, bytes).unwrap();
        assert!(
            Ledger::open_existing(&path, FP, publish).is_err(),
            "{bytes:?}"
        );
        assert!(loaded.ensure_unchanged().is_err());
        assert!(Ledger::create_new(&path, FP, publish).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        fs::write(&path, &original).unwrap();
        assert!(loaded.ensure_unchanged().is_err());
    };
    for pointer in ["", "/outcome", "/outcome/receipt"] {
        for wrong in [json!(null), json!(true), json!(0), json!("object")] {
            let mut value = valid.clone();
            *value.pointer_mut(pointer).unwrap() = wrong;
            refuse(&serde_json::to_vec(&value).unwrap());
        }
        for (key, value) in valid.pointer(pointer).unwrap().as_object().unwrap() {
            let member = format!("{}:{value}", json!(key));
            for other in [value.clone(), json!([value])] {
                let duplicate = format!("{}:{other}", json!(key));
                for replacement in [
                    format!("{member},{duplicate}"),
                    format!("{duplicate},{member}"),
                ] {
                    let raw = valid.to_string().replacen(&member, &replacement, 1);
                    assert_ne!(raw, valid.to_string());
                    refuse(raw.as_bytes());
                }
            }
        }
    }
}

#[test]
fn invalid_receipt_pins_never_advance_running() {
    let (dir, path, mut ledger, attempt) = fixture(true);
    let good = pin(&dir.path().join("receipt"), b"evidence");
    let outside = tempfile::tempdir().unwrap();
    let foreign = pin(&outside.path().join("receipt"), b"evidence");
    let large = pin(&dir.path().join("large"), &vec![0; 1024 * 1024 + 1]);
    let mut pins = vec![
        foreign,
        FilePin {
            byte_len: good.byte_len,
            ..large.clone()
        },
        large,
    ];
    for path in [
        PathBuf::from("receipt"),
        dir.path().join("missing"),
        dir.path().to_path_buf(),
        dir.path().join("child/../receipt"),
    ] {
        pins.push(FilePin {
            path,
            ..good.clone()
        });
    }
    for sha256 in [
        "0".repeat(64),
        good.sha256.to_uppercase(),
        format!("sha256:{}", good.sha256),
    ] {
        pins.push(FilePin {
            sha256,
            ..good.clone()
        });
    }
    pins.push(FilePin {
        byte_len: good.byte_len + 1,
        ..good.clone()
    });
    let before = fs::read(&path).unwrap();
    for receipt in pins {
        assert!(
            ledger.accept(attempt, receipt.clone()).is_err(),
            "accepted {receipt:?}"
        );
        assert_eq!(fs::read(&path).unwrap(), before);
        ledger.ensure_unchanged().unwrap();
    }
    ledger.accept(attempt, good).unwrap();
}

#[test]
fn accepted_receipt_is_rechecked_on_load_and_live_validation() {
    for missing in [false, true] {
        let (dir, path, mut ledger, attempt) = fixture(true);
        let receipt = pin(&dir.path().join("receipt"), b"evidence");
        ledger.accept(attempt, receipt.clone()).unwrap();
        if missing {
            fs::remove_file(&receipt.path).unwrap();
        } else {
            fs::write(&receipt.path, b"modified").unwrap();
        }
        assert!(Ledger::open_existing(&path, FP, publish).is_err());
        assert!(ledger.ensure_unchanged().is_err());
        fs::write(&receipt.path, b"evidence").unwrap();
        assert!(
            ledger.ensure_unchanged().is_err(),
            "receipt restoration cleared poison"
        );
    }
}

#[test]
fn unknown_is_attempt_bound_byte_bounded_and_terminal() {
    let (_dir, path, mut ledger, attempt) = fixture(true);
    assert!(ledger.unknown(JobId::new(), "wrong attempt").is_err());
    assert!(ledger.unknown(attempt, &"é".repeat(2049)).is_err());
    let reason = "é".repeat(2048);
    ledger.unknown(attempt, &reason).unwrap();
    let mut loaded = Ledger::open_existing(&path, FP, publish).unwrap();
    assert_eq!(loaded.outcome(), &Outcome::Unknown { attempt, reason });
    assert!(loaded.begin(attempt).is_err());
    assert!(loaded.unknown(attempt, "again").is_err());
    let before = fs::read(&path).unwrap();
    let mut value = read(&path);
    value["outcome"]["reason"] = json!("é".repeat(2049));
    put(&path, &value);
    assert!(Ledger::open_existing(&path, FP, publish).is_err());
    fs::write(&path, before).unwrap();
}

#[test]
fn exclusive_creation_and_strict_load_never_rebaseline() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("publication-state.json");
    for fingerprint in [
        "",
        "abc",
        &"A".repeat(64),
        &"g".repeat(64),
        &format!("sha256:{FP}"),
    ] {
        assert!(Ledger::create_new(&path, fingerprint, publish).is_err());
        assert!(!path.exists());
    }
    assert!(Ledger::open_existing(&path, FP, publish).is_err());
    let ledger = Ledger::create_new(&path, FP, publish).unwrap();
    assert!(Ledger::create_new(&path, FP, publish).is_err());
    ledger.ensure_unchanged().unwrap();
    let valid = read(&path);
    let mut values = vec![json!({}), json!(null)];
    for (field, value) in [
        ("schema_version", json!(2)),
        ("schema_version", json!(true)),
        ("schema_version", json!(1.0)),
        ("fingerprint", json!("a".repeat(64))),
        ("extra", json!(0)),
        ("outcome", json!({"status":"pending","extra":0})),
        ("outcome", json!({"status":"running"})),
        ("outcome", json!({"status":"failed"})),
        (
            "outcome",
            json!({"status":"unknown","attempt":"bad","reason":"x"}),
        ),
    ] {
        let mut v = valid.clone();
        v[field] = value;
        values.push(v);
    }
    for field in ["schema_version", "fingerprint", "outcome"] {
        let mut v = valid.clone();
        v.as_object_mut().unwrap().remove(field);
        values.push(v);
    }
    for value in values {
        put(&path, &value);
        let bytes = fs::read(&path).unwrap();
        assert!(
            Ledger::open_existing(&path, FP, publish).is_err(),
            "accepted {value}"
        );
        assert!(Ledger::create_new(&path, FP, publish).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    for bytes in [
        b"foreign bytes".to_vec(),
        vec![b' '; 65_537],
        br#"{"schema_version":1,"schema_version":1}"#.to_vec(),
    ] {
        fs::write(&path, &bytes).unwrap();
        assert!(Ledger::open_existing(&path, FP, publish).is_err());
        assert!(Ledger::create_new(&path, FP, publish).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn drift_before_each_transition_stays_poisoned_after_restoration() {
    for operation in ["begin", "accept", "unknown"] {
        for mode in ["format", "binding", "missing", "corrupt", "rollback"] {
            let (dir, path, _, attempt) = fixture(operation != "begin");
            let receipt = pin(&dir.path().join("receipt"), b"evidence");
            let mut ledger = Ledger::open_existing(&path, FP, publish).unwrap();
            let before = fs::read(&path).unwrap();
            match mode {
                "missing" => fs::remove_file(&path).unwrap(),
                "corrupt" => fs::write(&path, b"bad").unwrap(),
                _ => {
                    let mut v = read(&path);
                    if mode == "binding" {
                        v["fingerprint"] = json!("a".repeat(64));
                    }
                    if mode == "rollback" {
                        v["outcome"] = json!({"status":"pending"});
                    }
                    fs::write(&path, serde_json::to_vec_pretty(&v).unwrap()).unwrap();
                }
            }
            let result = match operation {
                "begin" => ledger.begin(attempt),
                "accept" => ledger.accept(attempt, receipt),
                _ => ledger.unknown(attempt, "uncertain"),
            };
            assert!(result.is_err());
            fs::write(&path, before).unwrap();
            assert!(ledger.ensure_unchanged().is_err());
            assert!(ledger.begin(attempt).is_err());
        }
    }
}

static FAULT_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn fail_before(_: &Path, _: &[u8]) -> Result<()> {
    FAULT_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    Err(std::io::Error::other("injected before write").into())
}
fn fail_after(path: &Path, bytes: &[u8]) -> Result<()> {
    publish(path, bytes)?;
    fail_before(path, bytes)
}
#[test]
fn persistence_errors_poison_without_retry_including_acknowledgement_loss() {
    use std::sync::atomic::Ordering::SeqCst;
    for (publisher, advanced) in [
        (fail_before as publication_ledger::Publisher, false),
        (fail_after, true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let reserved = dir.path().join("failed-create");
        assert!(Ledger::create_new(&reserved, FP, publisher).is_err());
        let evidence = fs::read(&reserved).unwrap();
        assert!(Ledger::create_new(&reserved, FP, publish).is_err());
        assert_eq!(fs::read(&reserved).unwrap(), evidence);
        assert_eq!(
            Ledger::open_existing(&reserved, FP, publish).is_ok(),
            advanced
        );
        for operation in ["begin", "accept", "unknown"] {
            let (dir, path, _, attempt) = fixture(operation != "begin");
            let receipt = pin(&dir.path().join("receipt"), b"evidence");
            let mut ledger = Ledger::open_existing(&path, FP, publisher).unwrap();
            let old = ledger.outcome().clone();
            let bytes = fs::read(&path).unwrap();
            let calls = FAULT_CALLS.load(SeqCst);
            let result = match operation {
                "begin" => ledger.begin(attempt),
                "accept" => ledger.accept(attempt, receipt.clone()),
                _ => ledger.unknown(attempt, "uncertain"),
            };
            assert!(result.is_err());
            assert_eq!(ledger.outcome(), &old);
            assert_eq!(fs::read(&path).unwrap() != bytes, advanced);
            assert!(ledger.ensure_unchanged().is_err());
            assert!(ledger.begin(attempt).is_err());
            assert!(ledger.accept(attempt, receipt).is_err());
            assert!(ledger.unknown(attempt, "retry").is_err());
            fs::write(&path, bytes).unwrap();
            assert!(ledger.ensure_unchanged().is_err());
            assert_eq!(FAULT_CALLS.load(SeqCst), calls + 1);
        }
    }
}

fn directory_link(target: &Path, link: &Path) {
    #[cfg(windows)]
    {
        let output = std::process::Command::new(std::env::var_os("COMSPEC").unwrap())
            .args(["/D", "/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "junction creation failed: {output:?}"
        );
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[test]
fn redirected_ancestors_and_nonregular_leaves_are_refused() {
    let (dir, path, mut ledger, attempt) = fixture(true);
    let target = tempfile::tempdir().unwrap();
    let target_ledger = target.path().join("publication-state.json");
    Ledger::create_new(&target_ledger, FP, publish).unwrap();
    let receipt = pin(&target.path().join("receipt"), b"evidence");
    let link = dir.path().join("redirect");
    directory_link(target.path(), &link);
    let linked_ledger = link.join("publication-state.json");
    assert!(Ledger::open_existing(&linked_ledger, FP, publish).is_err());
    assert!(Ledger::create_new(&link.join("new"), FP, publish).is_err());
    assert!(!target.path().join("new").exists());
    let redirected = FilePin {
        path: link.join("receipt"),
        ..receipt
    };
    assert!(ledger.accept(attempt, redirected).is_err());
    assert!(Ledger::open_existing(&link, FP, publish).is_err());
    assert!(Ledger::create_new(&link, FP, publish).is_err());
    assert!(Ledger::create_new(dir.path(), FP, publish).is_err());
    assert!(Ledger::create_new(&dir.path().join("x/../new"), FP, publish).is_err());
    ledger.ensure_unchanged().unwrap();
    assert_eq!(read(&path)["outcome"]["status"], "running");
    #[cfg(windows)]
    fs::remove_dir(&link).unwrap();
    #[cfg(unix)]
    fs::remove_file(&link).unwrap();
}

#[test]
fn accepted_pin_schema_and_replaced_receipt_ancestor_are_rejected() {
    let (dir, path, mut ledger, attempt) = fixture(true);
    let nested = dir.path().join("evidence");
    fs::create_dir(&nested).unwrap();
    let receipt = pin(&nested.join("receipt"), b"evidence");
    ledger.accept(attempt, receipt).unwrap();
    let valid = read(&path);
    for (field, value) in [
        ("extra", json!(0)),
        ("sha256", json!("A".repeat(64))),
        ("byte_len", json!(true)),
        ("byte_len", json!(8.0)),
        ("byte_len", json!(-1)),
        ("path", json!("receipt")),
    ] {
        let mut v = valid.clone();
        v["outcome"]["receipt"][field] = value;
        put(&path, &v);
        assert!(Ledger::open_existing(&path, FP, publish).is_err());
    }
    put(&path, &valid);
    let moved = dir.path().join("moved");
    fs::rename(&nested, &moved).unwrap();
    directory_link(&moved, &nested);
    assert!(Ledger::open_existing(&path, FP, publish).is_err());
    assert!(ledger.ensure_unchanged().is_err());
    #[cfg(windows)]
    fs::remove_dir(&nested).unwrap();
    #[cfg(unix)]
    fs::remove_file(&nested).unwrap();
}

#[test]
fn pending_begin_and_running_reopen_preserve_attempt() {
    let (_dir, path, mut ledger, attempt) = fixture(false);
    assert_eq!(ledger.outcome(), &Outcome::Pending);
    assert!(ledger.unknown(attempt, "not running").is_err());
    ledger.begin(attempt).unwrap();
    ledger.ensure_unchanged().unwrap();
    let mut restored = Ledger::open_existing(&path, FP, publish).unwrap();
    assert_eq!(restored.outcome(), &Outcome::Running { attempt });
    assert!(restored.begin(JobId::new()).is_err());
}
