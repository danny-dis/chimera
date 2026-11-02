use super::Plan;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

fn fixture() -> (tempfile::TempDir, Plan) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("node.md"), "plan admission fixture").unwrap();
    fs::write(dir.path().join("node.md.checks.json"), "{}").unwrap();
    for name in ["program.bin", "publish.py", "helper.py"] {
        fs::write(dir.path().join(name), format!("synthetic pin for {name}\n")).unwrap();
    }
    let pin = |name: &str| {
        let path = dir.path().join(name);
        json!({"path": path, "sha256": format!("{:x}", Sha256::digest(fs::read(&path).unwrap()))})
    };
    let manifest = json!({
        "schema_version": 1,
        "nodes": [{"id": "app", "depends_on": [], "spec": "node.md",
            "test_command": "unused", "owns": ["app.txt"]}],
        "final_command": "unused",
        "publication": {
            "program": pin("program.bin"), "script": pin("publish.py"),
            "inputs": [pin("helper.py")], "args": [],
            "target": "zoey-bots/plan-admission-fixture", "ref_name": "refs/heads/main",
            "timeout_secs": 60
        }
    });
    let path = dir.path().join("plan.json");
    fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let plan = Plan::load(&path).unwrap();
    plan.ensure_unchanged().unwrap();
    (dir, plan)
}

#[test]
fn loaded_plan_rechecks_publication_pin_bytes() {
    for field in ["program", "script", "inputs"] {
        let (_dir, plan) = fixture();
        let policy = plan.publication.as_ref().unwrap();
        let path: &Path = match field {
            "program" => &policy.program.path,
            "script" => &policy.script.path,
            _ => &policy.inputs[0].path,
        };
        fs::write(path, "changed bytes after Plan::load\n").unwrap();
        let error = plan.ensure_unchanged().unwrap_err().to_string();
        assert!(
            error.contains("frozen publication input changed"),
            "{field}: {error}"
        );
    }
}

#[test]
fn loaded_plan_rejects_publication_shape_mutation_or_removal() {
    for field in ["remove", "target", "ref", "timeout", "args", "inputs"] {
        let (_dir, mut plan) = fixture();
        if field == "remove" {
            plan.publication = None;
        } else {
            let policy = plan.publication.as_mut().unwrap();
            match field {
                "target" => policy.target = "zoey-bots/another-valid-target".into(),
                "ref" => policy.ref_name = "refs/heads/another-valid-ref".into(),
                "timeout" => policy.timeout_secs += 1,
                "args" => policy.args.push("another-valid-argument".into()),
                _ => policy.inputs.clear(),
            }
        }
        let error = plan.ensure_unchanged().unwrap_err().to_string();
        assert!(
            error.contains("validated workflow plan was mutated"),
            "{field}: {error}"
        );
    }
}
