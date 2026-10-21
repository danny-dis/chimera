use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const REQUIRED: [&str; 12] = [
    "--node",
    "--protected-root",
    "--approved-obligations-sha256",
    "--evaluator-sha256",
    "--original-root",
    "--original-entry",
    "--candidate-root",
    "--candidate-entry",
    "--obligations",
    "--evaluator",
    "--evidence",
    "--work-dir",
];

fn compare(cwd: &Path, args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .current_dir(cwd)
        .args(["ree", "reconstruction", "compare"])
        .args(args)
        .output()
        .unwrap()
}

fn placeholder_args(root: &Path) -> Vec<String> {
    REQUIRED
        .iter()
        .flat_map(|flag| {
            let value = if flag.ends_with("sha256") {
                "a".repeat(64)
            } else {
                root.join(flag.trim_start_matches('-'))
                    .to_string_lossy()
                    .into_owned()
            };
            [(*flag).to_owned(), value]
        })
        .collect()
}

#[test]
fn reconstruction_compare_help_exposes_all_explicit_inputs_and_limits() {
    let temp = tempfile::tempdir().unwrap();
    let output = compare(temp.path(), &["--help".into()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let help = String::from_utf8(output.stdout).unwrap();
    for flag in REQUIRED.into_iter().chain([
        "--trusted-local-execution",
        "--deadline-ms",
        "--total-deadline-ms",
        "--stdout-bytes",
        "--stderr-bytes",
        "--heap-mb",
        "--max-files",
        "--max-source-bytes",
        "--max-scenarios",
    ]) {
        assert!(help.contains(flag), "missing {flag}: {help}");
    }
    for value in [
        "30000", "120000", "65536", "8192", "128", "4096", "67108864", "64",
    ] {
        assert!(
            help.contains(&format!("[default: {value}]")),
            "missing default {value}: {help}"
        );
    }
    assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
}

#[test]
fn compare_requires_every_explicit_input_including_both_operator_pins() {
    let temp = tempfile::tempdir().unwrap();
    for missing in REQUIRED {
        let args: Vec<String> = placeholder_args(temp.path())
            .as_chunks::<2>()
            .0
            .iter()
            .filter(|pair| pair[0] != missing)
            .flat_map(|pair| pair.iter().cloned())
            .chain(std::iter::once("--trusted-local-execution".into()))
            .collect();
        let output = compare(temp.path(), &args);
        assert!(!output.status.success(), "accepted missing {missing}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("required"),
            "not a required-argument failure: {error}"
        );
        assert!(
            error.contains(missing),
            "missing {missing} diagnostic: {error}"
        );
        assert!(output.stdout.is_empty());
    }
    assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
}

#[test]
fn compare_without_execution_acknowledgement_has_no_side_effects() {
    let temp = tempfile::tempdir().unwrap();
    let output = compare(temp.path(), &placeholder_args(temp.path()));
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("trusted-local") || error.contains("trusted local"),
        "must reject missing acknowledgement before inspecting paths: {error}"
    );
    assert!(output.stdout.is_empty());
    assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
}

struct Case {
    _temp: tempfile::TempDir,
    root: PathBuf,
    args: Vec<String>,
}

impl Case {
    fn new(candidate: &str) -> Self {
        use serde_json::json;
        let temp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(temp.path()).unwrap();
        let output = Command::new("node")
            .args(["-p", "process.execPath"])
            .output()
            .expect("Node is required for real reconstruction CLI tests");
        assert!(output.status.success());
        let node = PathBuf::from(String::from_utf8(output.stdout).unwrap().trim());
        let hash = |bytes: &[u8]| -> String {
            use std::io::Write;
            let mut child = Command::new(&node)
                .args(["-e", "const fs=require('node:fs'),c=require('node:crypto');process.stdout.write(c.createHash('sha256').update(fs.readFileSync(0)).digest('hex'))"])
                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            child.stdin.take().unwrap().write_all(bytes).unwrap();
            let output = child.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).unwrap()
        };
        for dir in ["original", "candidate", "protected"] {
            std::fs::create_dir(root.join(dir)).unwrap();
        }
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ree/reconstruction");
        std::fs::copy(fixture.join("original.cjs"), root.join("original/main.cjs")).unwrap();
        std::fs::copy(fixture.join(candidate), root.join("candidate/main.cjs")).unwrap();
        let evaluator = root.join("protected/scenarios.json");
        std::fs::copy(fixture.join("scenarios.json"), &evaluator).unwrap();
        let original = root.join("original");
        // Authored selected-field contract, not live-provider evidence.
        let evidence = json!({
            "evidence_id":format!("ev_{}", "a".repeat(64)), "operation":"analyze_javascript_application",
            "predicate_type":"rea.javascript-application-analysis",
            "provider":{"id":"rea-javascript-application","name":"authored CLI test","version":"synthetic"},
            "analysis_profile":null, "raw_result":null, "confidence":"derived", "authority":"shipped-artifact",
            "subject":{"digest":{"sha256":"b".repeat(64)},"local_path":original,"format":"directory"},
            "limitations":["Synthetic contract; not live-provider evidence."],
            "normalized_result":{"input_path":original,"format":"directory","root_artifact_sha256":"b".repeat(64),
                "integrity_contradictions":[],"limitations":[],
                "graph":{"schema":"JavaScriptApplicationGraph","nodes":[],"edges":[],
                    "coverage":{"status":"complete","truncated":false,"omitted_count":0,"limits":[]}}}
        });
        let evidence_bytes = serde_json::to_vec(&evidence).unwrap();
        std::fs::write(root.join("protected/evidence.json"), &evidence_bytes).unwrap();
        let obligations = json!({
            "schema":"ghost-ree-obligations-v1", "approved_by":"fixture-operator", "evidence_id":evidence["evidence_id"],
            "evidence_sha256":hash(&evidence_bytes), "artifact_sha256":"b".repeat(64),
            "source_sha256":ghost_ree::reconstruction::source_digest(&original, 4096, 67108864).unwrap(),
            "obligations":[{"id":"bounded-sum","statement":"Sum authored bounded integer inputs.",
                "evidence_pointer":"/normalized_result/graph",
                "evidence_value_sha256":hash(&serde_json::to_vec(&evidence["normalized_result"]["graph"]).unwrap())}]
        });
        let obligation_bytes = serde_json::to_vec(&obligations).unwrap();
        std::fs::write(root.join("protected/approved.json"), &obligation_bytes).unwrap();
        let mut args = Vec::new();
        for (flag, value) in [
            ("--node", node.to_string_lossy().into_owned()),
            (
                "--protected-root",
                root.join("protected").to_string_lossy().into_owned(),
            ),
            ("--approved-obligations-sha256", hash(&obligation_bytes)),
            (
                "--evaluator-sha256",
                hash(&std::fs::read(&evaluator).unwrap()),
            ),
            ("--original-root", original.to_string_lossy().into_owned()),
            ("--original-entry", "main.cjs".into()),
            (
                "--candidate-root",
                root.join("candidate").to_string_lossy().into_owned(),
            ),
            ("--candidate-entry", "main.cjs".into()),
            (
                "--obligations",
                root.join("protected/approved.json")
                    .to_string_lossy()
                    .into_owned(),
            ),
            ("--evaluator", evaluator.to_string_lossy().into_owned()),
            (
                "--evidence",
                root.join("protected/evidence.json")
                    .to_string_lossy()
                    .into_owned(),
            ),
            (
                "--work-dir",
                root.join("work").to_string_lossy().into_owned(),
            ),
        ] {
            args.extend([flag.into(), value]);
        }
        args.push("--trusted-local-execution".into());
        Self {
            _temp: temp,
            root,
            args,
        }
    }

    fn run(&self) -> Output {
        compare(&self.root, &self.args)
    }
}

#[test]
fn successful_comparison_prints_json_receipt_without_claiming_general_equivalence() {
    let case = Case::new("equivalent.cjs");
    let output = case.run();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let receipt: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(receipt["state"], "passed");
    assert_eq!(receipt["general_equivalence"], false);
    assert_eq!(receipt["integrity_verified"], true);
    assert_eq!(receipt["scenarios"].as_array().unwrap().len(), 4);
}

#[test]
fn failed_comparison_prints_json_receipt_and_exits_nonzero() {
    let case = Case::new("wrong.cjs");
    let output = case.run();
    assert!(!output.status.success());
    let receipt: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "receipt missing: {e}; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    assert_eq!(receipt["state"], "failed");
    assert!(receipt["scenarios"]
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row["candidate_matches"] == false));
}

#[test]
fn inconclusive_comparison_prints_json_receipt_and_exits_nonzero() {
    let case = Case::new("equivalent.cjs");
    std::fs::write(case.root.join("candidate/main.cjs"), "process.exit(2)").unwrap();
    let output = case.run();
    assert!(!output.status.success());
    let receipt: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "receipt missing: {e}; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    assert_eq!(receipt["state"], "inconclusive");
    assert!(receipt["error"].is_string());
}

#[test]
fn unapproved_evaluator_pin_is_rejected_before_work_directory_creation() {
    let mut case = Case::new("equivalent.cjs");
    let pin = case
        .args
        .iter()
        .position(|arg| arg == "--evaluator-sha256")
        .unwrap();
    case.args[pin + 1] = "0".repeat(64);
    let output = case.run();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!case.root.join("work").exists());
}
