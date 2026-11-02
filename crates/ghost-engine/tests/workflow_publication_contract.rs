use ghost_engine::workflow::{InputPin, Plan, PublicationPolicy};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::Path};

fn pin(path: &Path) -> Value {
    let mut file = fs::File::open(path).unwrap();
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let count = file.read(&mut buffer).unwrap();
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    json!({"path": path, "sha256": format!("{:x}", hash.finalize())})
}

struct Fixture {
    dir: tempfile::TempDir,
    manifest: Value,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("node.md"), "admission fixture").unwrap();
        fs::write(dir.path().join("node.md.checks.json"), "{}").unwrap();
        fs::write(dir.path().join("publish.py"), "# trusted entry\n").unwrap();
        fs::write(dir.path().join("helper.py"), "# trusted helper\n").unwrap();
        // Synthetic pin bytes exercise admission, not interpreter authenticity.
        fs::write(dir.path().join("program.bin"), "admission-only program pin").unwrap();
        let manifest = json!({
            "schema_version": 1,
            "nodes": [{"id": "app", "depends_on": [], "spec": "node.md",
                "test_command": "unused", "owns": ["app.txt"]}],
            "final_command": "unused",
            "publication": {
                "program": pin(&dir.path().join("program.bin")),
                "script": pin(&dir.path().join("publish.py")),
                "args": ["--mode", "publish"],
                "inputs": [pin(&dir.path().join("helper.py"))],
                "target": "zoey-bots/new-app",
                "ref_name": "refs/heads/main",
                "timeout_secs": 60
            }
        });
        Self { dir, manifest }
    }

    fn load(&self) -> ghost_core::error::Result<Plan> {
        let path = self.dir.path().join("plan.json");
        fs::write(&path, serde_json::to_vec(&self.manifest).unwrap()).unwrap();
        Plan::load(&path)
    }
}

#[test]
fn valid_publication_policy_is_admitted_without_execution() {
    let mut fixture = Fixture::new();
    // This native executable is pinned for admission, never invoked as Python.
    fixture.manifest["publication"]["program"] = pin(&std::env::current_exe().unwrap());
    let loaded = fixture.load();
    assert!(
        loaded.is_ok(),
        "valid frozen publication policy rejected: {loaded:?}"
    );
    let serialized = serde_json::to_value(loaded.unwrap()).unwrap();
    assert_eq!(serialized["publication"]["target"], "zoey-bots/new-app");
    assert_eq!(
        serialized["frozen_shape"]["publication"],
        serialized["publication"]
    );
}

#[test]
fn legacy_plan_shape_omits_publication_including_explicit_null() {
    let mut f = Fixture::new();
    f.manifest.as_object_mut().unwrap().remove("publication");
    let absent = serde_json::to_value(f.load().unwrap()).unwrap();
    assert!(absent.get("publication").is_none());
    assert_eq!(
        absent["frozen_shape"],
        json!({
            "nodes": absent["nodes"], "final_command": "unused"
        })
    );
    f.manifest["publication"] = Value::Null;
    assert_eq!(serde_json::to_value(f.load().unwrap()).unwrap(), absent);
}

#[test]
fn target_and_ref_must_be_bounded_safe_identifiers() {
    let mut f = Fixture::new();
    for target in [
        "other/app",
        "Zoey-bots/app",
        "zoey-bots/",
        "zoey-bots/..",
        "zoey-bots/app/extra",
        "zoey-bots/a b",
        "zoey-bots/a\\b",
        "zoey-bots/a:bad",
    ] {
        f.manifest["publication"]["target"] = target.into();
        assert!(f.load().is_err(), "accepted target {target:?}");
    }
    f.manifest["publication"]["target"] = format!("zoey-bots/{}", "x".repeat(101)).into();
    assert!(f.load().is_err());
    f.manifest["publication"]["target"] = "zoey-bots/app".into();
    for branch in [
        "main",
        "refs/tags/main",
        "refs/heads/",
        "refs/heads/a..b",
        "refs/heads/a//b",
        "refs/heads/.hidden",
        "refs/heads/a.lock",
        "refs/heads/a.",
        "refs/heads/a b",
        "refs/heads/a@{b}",
        "refs/heads/a\\b",
    ] {
        f.manifest["publication"]["ref_name"] = branch.into();
        assert!(f.load().is_err(), "accepted ref {branch:?}");
    }
}

#[test]
fn timeout_and_argument_budgets_are_enforced() {
    let mut f = Fixture::new();
    for timeout in [0, 3601, u64::MAX] {
        f.manifest["publication"]["timeout_secs"] = timeout.into();
        assert!(f.load().is_err(), "accepted timeout {timeout}");
    }
    f.manifest["publication"]["timeout_secs"] = 60.into();
    for args in [
        json!(vec!["x"; 129]),
        json!(["x".repeat(32769)]),
        json!(["x".repeat(16384), "x".repeat(16385)]),
        json!(["bad\u{0}arg"]),
    ] {
        f.manifest["publication"]["args"] = args;
        assert!(f.load().is_err(), "accepted unsafe argument budget");
    }
    f.manifest["publication"]["args"] = json!([]);
    f.manifest["publication"]["inputs"] =
        json!(vec![f.manifest["publication"]["script"].clone(); 129]);
    assert!(f.load().is_err(), "accepted unbounded supporting pins");
}

#[test]
fn exact_budget_boundaries_and_new_app_main_are_admitted() {
    let mut f = Fixture::new();
    f.manifest["publication"]["timeout_secs"] = 3600.into();
    f.manifest["publication"]["args"] = json!(vec!["x".repeat(256); 128]);
    let plan = f.load().unwrap();
    assert_eq!(plan.publication.unwrap().ref_name, "refs/heads/main");
}

#[test]
fn required_program_and_script_cannot_be_replaced_by_empty_inputs() {
    for field in ["program", "script"] {
        let mut f = Fixture::new();
        f.manifest["publication"]["inputs"] = json!([]);
        f.manifest["publication"]
            .as_object_mut()
            .unwrap()
            .remove(field);
        assert!(f.load().is_err(), "missing {field} was accepted");
    }
}

#[test]
fn pins_require_exact_hashes_absolute_existing_regular_files() {
    let mut f = Fixture::new();
    for field in ["program", "script"] {
        let original = f.manifest["publication"][field].clone();
        for bad_hash in [
            "f".repeat(64),
            "A".repeat(64),
            "f".repeat(63),
            "g".repeat(64),
            format!(" {}", "a".repeat(64)),
        ] {
            f.manifest["publication"][field]["sha256"] = bad_hash.into();
            assert!(f.load().is_err(), "accepted {field} bad hash");
        }
        f.manifest["publication"][field] = original.clone();
        for bad_path in [
            std::path::PathBuf::from("publish.py"),
            f.dir.path().join("missing.py"),
            f.dir.path().to_path_buf(),
        ] {
            f.manifest["publication"][field]["path"] = json!(bad_path);
            assert!(f.load().is_err(), "accepted {field} bad path");
        }
        f.manifest["publication"][field] = original;
    }
    f.manifest["publication"]["inputs"][0]["sha256"] = "0".repeat(64).into();
    assert!(f.load().is_err());
}

#[test]
fn unknown_policy_and_pin_fields_are_rejected() {
    let mut f = Fixture::new();
    f.manifest["publication"]["shell"] = true.into();
    assert!(f.load().is_err());
    f.manifest["publication"]
        .as_object_mut()
        .unwrap()
        .remove("shell");
    f.manifest["publication"]["program"]["trusted"] = true.into();
    assert!(f.load().is_err());
}

#[test]
fn every_declared_pin_is_rechecked_after_freeze() {
    for field in ["program", "script", "inputs"] {
        let mut f = Fixture::new();
        let changed = f.dir.path().join("changed-trusted-input");
        fs::write(&changed, "original pin bytes").unwrap();
        if field == "inputs" {
            f.manifest["publication"]["inputs"][0] = pin(&changed);
        } else {
            f.manifest["publication"][field] = pin(&changed);
        }
        let policy = f.load().unwrap().publication.unwrap();
        policy.ensure_unchanged().unwrap();
        fs::write(&changed, "# mutated trusted input\n").unwrap();
        let error = policy.ensure_unchanged().unwrap_err().to_string();
        assert!(
            error.contains("frozen publication input changed"),
            "{field}: {error}"
        );
    }
}

#[test]
fn supporting_pins_are_required_and_paths_are_frozen_once() {
    let f = Fixture::new();
    let mut policy: PublicationPolicy =
        serde_json::from_value(f.manifest["publication"].clone()).unwrap();
    let hash = policy.script.sha256.clone();
    policy.script.path = f.dir.path().join(".").join("publish.py");
    policy.freeze(f.dir.path()).unwrap();
    let pin: &InputPin = &policy.script;
    assert_eq!(
        pin.path,
        f.dir.path().join("publish.py").canonicalize().unwrap()
    );
    assert_eq!(pin.sha256, hash);
    fs::remove_file(f.dir.path().join("helper.py")).unwrap();
    assert!(policy.ensure_unchanged().is_err());
}

#[test]
fn program_script_and_supporting_pins_cannot_be_candidate_owned() {
    let f = Fixture::new();
    let policy = f.load().unwrap().publication.unwrap();
    let other = tempfile::tempdir().unwrap();
    policy.ensure_disjoint(other.path()).unwrap();
    let outside = other.path().join("external-input");
    fs::write(&outside, "external pin").unwrap();
    let outside: InputPin = serde_json::from_value(pin(&outside)).unwrap();
    for field in ["program", "script", "inputs"] {
        let mut isolated = policy.clone();
        isolated.program = outside.clone();
        isolated.script = outside.clone();
        isolated.inputs.clear();
        match field {
            "program" => isolated.program = policy.program.clone(),
            "script" => isolated.script = policy.script.clone(),
            _ => isolated.inputs = policy.inputs.clone(),
        }
        assert!(
            isolated.ensure_disjoint(f.dir.path()).is_err(),
            "candidate-owned {field}"
        );
    }
}

#[test]
fn linked_ancestors_are_rejected_on_admission_and_recheck() {
    let mut f = Fixture::new();
    let mut policy = f.load().unwrap().publication.unwrap();
    let alias = f.dir.path().join("alias");
    #[cfg(windows)]
    assert!(std::process::Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/J"])
        .arg(&alias)
        .arg(f.dir.path())
        .output()
        .unwrap()
        .status
        .success());
    #[cfg(unix)]
    std::os::unix::fs::symlink(f.dir.path(), &alias).unwrap();
    f.manifest["publication"]["script"]["path"] = json!(alias.join("publish.py"));
    let admission = f.load();
    policy.script.path = alias.join("publish.py");
    let recheck = policy.ensure_unchanged();
    #[cfg(windows)]
    fs::remove_dir(&alias).unwrap();
    #[cfg(unix)]
    fs::remove_file(&alias).unwrap();
    for error in [
        admission.unwrap_err().to_string(),
        recheck.unwrap_err().to_string(),
    ] {
        assert!(error.contains("links or reparse points"), "{error}");
    }
}
