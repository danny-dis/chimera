use ghost_ree::reconstruction::{
    source_digest, verify, VerificationConfig, VerificationRequest, VerificationState,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn write(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/ree/reconstruction")
        .join(name)
}

struct Case {
    _temp: tempfile::TempDir,
    config: VerificationConfig,
    request: VerificationRequest,
}
impl Case {
    fn new(candidate: &str) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(temp.path()).unwrap();
        for name in ["original", "candidate", "protected"] {
            std::fs::create_dir(root.join(name)).unwrap();
        }
        std::fs::copy(fixture("original.cjs"), root.join("original/main.cjs")).unwrap();
        std::fs::copy(fixture(candidate), root.join("candidate/main.cjs")).unwrap();
        let evaluator = root.join("protected/scenarios.json");
        std::fs::copy(fixture("scenarios.json"), &evaluator).unwrap();
        let original = root.join("original");
        // Synthetic selected-field provider contract, never represented as a live REA result.
        let evidence = json!({
            "evidence_id":format!("ev_{}", "a".repeat(64)), "operation":"analyze_javascript_application",
            "predicate_type":"rea.javascript-application-analysis", "provider":{"id":"rea-javascript-application","name":"authored test","version":"synthetic"},
            "analysis_profile":null, "raw_result":null, "confidence":"derived", "authority":"shipped-artifact",
            "subject":{"digest":{"sha256":"b".repeat(64)},"local_path":original,"format":"directory"},
            "limitations":["Synthetic contract; not live-provider evidence."],
            "normalized_result":{"input_path":original,"format":"directory","root_artifact_sha256":"b".repeat(64),"integrity_contradictions":[],
                "limitations":[],"graph":{"schema":"JavaScriptApplicationGraph","nodes":[],"edges":[],
                    "coverage":{"status":"complete","truncated":false,"omitted_count":0,"limits":[]}}}
        });
        let evidence_path = root.join("protected/evidence.json");
        write(&evidence_path, &evidence);
        let obligations = root.join("protected/approved.json");
        write(
            &obligations,
            &json!({
                "schema":"ghost-ree-obligations-v1", "approved_by":"fixture-operator", "evidence_id":evidence["evidence_id"],
                "evidence_sha256":hash(&std::fs::read(&evidence_path).unwrap()), "artifact_sha256":"b".repeat(64),
                "source_sha256":source_digest(&original, 32, 1048576).unwrap(),
                "obligations":[{"id":"bounded-sum", "statement":"Sum authored bounded integer inputs.",
                    "evidence_pointer":"/normalized_result/graph", "evidence_value_sha256":hash(&serde_json::to_vec(&evidence["normalized_result"]["graph"]).unwrap())}]
            }),
        );
        let config = VerificationConfig {
            node: PathBuf::from("C:/Users/pc/bin/node.exe"),
            protected_root: root.join("protected"),
            approved_obligations_sha256: hash(&std::fs::read(&obligations).unwrap()),
            evaluator_sha256: hash(&std::fs::read(&evaluator).unwrap()),
            deadline_ms: 30000,
            total_deadline_ms: 180000,
            stdout_bytes: 65536,
            stderr_bytes: 8192,
            heap_mb: 64,
            max_files: 32,
            max_source_bytes: 1048576,
            max_scenarios: 16,
        };
        let request = VerificationRequest {
            trusted_local_execution: true,
            original_root: original,
            original_entry: PathBuf::from("main.cjs"),
            candidate_root: root.join("candidate"),
            candidate_entry: PathBuf::from("main.cjs"),
            obligations,
            evaluator,
            evidence: evidence_path,
            work_dir: root.join("work"),
        };
        Self {
            _temp: temp,
            config,
            request,
        }
    }
    fn script(&self, source: &str) {
        std::fs::write(self.request.candidate_root.join("main.cjs"), source).unwrap();
    }
    fn approve(&mut self, mutate: impl FnOnce(&mut Value)) {
        let mut v: Value =
            serde_json::from_slice(&std::fs::read(&self.request.obligations).unwrap()).unwrap();
        mutate(&mut v);
        write(&self.request.obligations, &v);
        self.config.approved_obligations_sha256 =
            hash(&std::fs::read(&self.request.obligations).unwrap());
    }
}

#[tokio::test]
async fn authored_equivalent_candidate_passes_fixed_independent_scenarios() {
    let c = Case::new("equivalent.cjs");
    let receipt = verify(&c.config, &c.request).await.unwrap();
    assert_eq!(receipt.state, VerificationState::Passed);
    assert_eq!(receipt.scenarios.len(), 4);
    assert_eq!(receipt.before, receipt.after);
    assert!(!receipt.general_equivalence);
    assert!(receipt.integrity_verified);
    assert_ne!(
        receipt.before.original_source_sha256,
        receipt.before.candidate_source_sha256
    );
    assert_eq!(serde_json::to_value(&receipt).unwrap()["state"], "passed");
}
#[tokio::test]
async fn wrong_candidate_fails_instead_of_self_approving() {
    let c = Case::new("wrong.cjs");
    let receipt = verify(&c.config, &c.request).await.unwrap();
    assert_eq!(receipt.state, VerificationState::Failed);
    assert!(receipt
        .scenarios
        .iter()
        .any(|s| s.candidate_matches == Some(false)));
}
#[tokio::test]
async fn execution_requires_explicit_authorization_before_any_writes() {
    let mut c = Case::new("equivalent.cjs");
    c.request.trusted_local_execution = false;
    assert!(verify(&c.config, &c.request).await.is_err());
    assert!(!c.request.work_dir.exists());
}
#[tokio::test]
async fn builder_cannot_redefine_pinned_obligations_or_evaluator() {
    for evaluator in [false, true] {
        let c = Case::new("equivalent.cjs");
        std::fs::write(
            if evaluator {
                &c.request.evaluator
            } else {
                &c.request.obligations
            },
            b"{}",
        )
        .unwrap();
        assert!(verify(&c.config, &c.request).await.is_err());
        assert!(!c.request.work_dir.exists());
    }
}
#[tokio::test]
async fn protected_files_cannot_live_in_builder_mutation_scope() {
    let mut c = Case::new("equivalent.cjs");
    c.config.protected_root = c.request.candidate_root.clone();
    assert!(verify(&c.config, &c.request).await.is_err());
}
#[tokio::test]
async fn stale_source_and_retained_evidence_are_rejected_before_execution() {
    for evidence in [false, true] {
        let c = Case::new("equivalent.cjs");
        let path = if evidence {
            c.request.evidence.clone()
        } else {
            c.request.original_root.join("main.cjs")
        };
        std::fs::write(path, b"changed").unwrap();
        assert!(verify(&c.config, &c.request).await.is_err());
        assert!(!c.request.work_dir.exists());
    }
}
#[tokio::test]
async fn wrong_artifact_or_missing_evidence_pointer_is_not_an_obligation() {
    for pointer in [false, true] {
        let mut c = Case::new("equivalent.cjs");
        c.approve(|v| {
            if pointer {
                v["obligations"][0]["evidence_pointer"] = json!("/missing");
            } else {
                v["artifact_sha256"] = json!("c".repeat(64));
            }
        });
        assert!(verify(&c.config, &c.request).await.is_err());
    }
}
#[tokio::test]
async fn uncovered_or_duplicate_scenarios_cannot_pass() {
    for duplicate in [false, true] {
        let mut c = Case::new("equivalent.cjs");
        let mut scenarios: Value =
            serde_json::from_slice(&std::fs::read(&c.request.evaluator).unwrap()).unwrap();
        if duplicate {
            scenarios["scenarios"][1]["id"] = scenarios["scenarios"][0]["id"].clone();
        } else {
            scenarios["scenarios"] = json!([]);
        }
        write(&c.request.evaluator, &scenarios);
        c.config.evaluator_sha256 = hash(&std::fs::read(&c.request.evaluator).unwrap());
        assert!(verify(&c.config, &c.request).await.is_err());
    }
}
#[tokio::test]
async fn nonzero_malformed_timeout_and_overflow_are_inconclusive() {
    for source in [
        "process.exit(2)",
        "console.log('not JSON')",
        "setInterval(()=>{},1000)",
        "process.stdout.write('x'.repeat(200000))",
    ] {
        let mut c = Case::new("equivalent.cjs");
        c.script(source);
        c.config.deadline_ms = if source.starts_with("setInterval") {
            100
        } else {
            30000
        };
        let receipt = verify(&c.config, &c.request).await.unwrap();
        assert_eq!(receipt.state, VerificationState::Inconclusive, "{source}");
        assert!(receipt.error.is_some());
    }
}
#[tokio::test]
async fn original_disagreement_with_independent_oracle_is_inconclusive() {
    let mut c = Case::new("equivalent.cjs");
    std::fs::copy(
        fixture("wrong.cjs"),
        c.request.original_root.join("main.cjs"),
    )
    .unwrap();
    let digest = source_digest(&c.request.original_root, 32, 1048576).unwrap();
    c.approve(|v| v["source_sha256"] = json!(digest));
    assert_eq!(
        verify(&c.config, &c.request).await.unwrap().state,
        VerificationState::Inconclusive
    );
}
#[tokio::test]
async fn candidate_mutation_of_evaluator_is_detected_even_with_correct_outputs() {
    let c = Case::new("equivalent.cjs");
    let target = serde_json::to_string(&c.request.evaluator).unwrap();
    c.script(&format!(
        "require('node:fs').writeFileSync({target}, '{{}}'); console.log(JSON.stringify(0));"
    ));
    let receipt = verify(&c.config, &c.request).await.unwrap();
    assert_eq!(receipt.state, VerificationState::Inconclusive);
    assert!(!receipt.integrity_verified);
    assert_ne!(receipt.before, receipt.after);
}
#[tokio::test]
async fn empty_directory_source_mutation_is_detected() {
    let c = Case::new("equivalent.cjs");
    let target = serde_json::to_string(&c.request.candidate_root.join("extra")).unwrap();
    c.script(&format!(
        "require('node:fs').mkdirSync({target}); console.log(JSON.stringify(0));"
    ));
    let receipt = verify(&c.config, &c.request).await.unwrap();
    assert_eq!(receipt.state, VerificationState::Inconclusive);
    assert!(!receipt.integrity_verified);
}
#[tokio::test]
async fn child_environment_does_not_inherit_secrets_or_node_options() {
    let c = Case::new("equivalent.cjs");
    c.script("const a=JSON.parse(process.argv[2]); const leak=Object.keys(process.env).some(k=>/TOKEN|SECRET|NODE_OPTIONS|NODE_PATH/i.test(k)); console.log(JSON.stringify(leak ? -999 : a.values.reduce((x,y)=>x+y,0)));");
    assert_eq!(
        verify(&c.config, &c.request).await.unwrap().state,
        VerificationState::Passed
    );
}
#[tokio::test]
async fn collisions_relative_node_paths_and_zero_quotas_are_rejected() {
    for mode in 0..3 {
        let mut c = Case::new("equivalent.cjs");
        match mode {
            0 => std::fs::create_dir(&c.request.work_dir).unwrap(),
            1 => c.config.node = PathBuf::from("node"),
            _ => c.config.max_scenarios = 0,
        }
        assert!(verify(&c.config, &c.request).await.is_err());
    }
}

// Reviewer regressions: real authored Node executions, not mocked process results.
#[tokio::test]
async fn retained_stdout_overwrite_by_correct_candidate_is_inconclusive() {
    let c = Case::new("equivalent.cjs");
    let retained = c.request.work_dir.join("0000-original.stdout");
    let target = serde_json::to_string(&retained).unwrap();
    c.script(&format!(
        "require('node:fs').writeFileSync({target}, 'null'); \
         const {{values}}=JSON.parse(process.argv[2]); \
         console.log(JSON.stringify(values.reduce((a,b)=>a+b,0)));"
    ));
    let receipt = verify(&c.config, &c.request).await.unwrap();
    // These assertions distinguish the integrity defect from Node startup failure.
    assert!(
        receipt
            .scenarios
            .iter()
            .any(|row| row.original_matches == Some(true) && row.candidate_matches == Some(true)),
        "the otherwise-correct candidate must actually execute: {receipt:?}"
    );
    assert_eq!(std::fs::read(&retained).unwrap(), b"null");
    let expected_hash = receipt.scenarios[0]
        .original_stdout_sha256
        .as_ref()
        .unwrap();
    assert_ne!(&hash(&std::fs::read(&retained).unwrap()), expected_hash);
    assert_eq!(
        receipt.before, receipt.after,
        "source/protected mutation is not the trigger"
    );
    assert_eq!(
        receipt.state,
        VerificationState::Inconclusive,
        "retained output bytes disagree with the receipt's captured output hash"
    );
    assert!(
        receipt
            .error
            .as_deref()
            .is_some_and(|error| error.contains("0000-original.stdout")),
        "diagnose the exact artifact: {receipt:?}"
    );
    let durable: Value =
        serde_json::from_slice(&std::fs::read(c.request.work_dir.join("receipt.json")).unwrap())
            .unwrap();
    assert_eq!(durable["state"], "inconclusive");
}

#[tokio::test]
async fn receipt_binds_canonical_entrypoints_and_effective_limits() {
    let mut c = Case::new("equivalent.cjs");
    // Two entries in each unchanged tree agree on the bounded scenarios, but
    // differ outside them. Choosing another entry must change run identity.
    for root in [&c.request.original_root, &c.request.candidate_root] {
        std::fs::write(
            root.join("alternate.cjs"),
            "const {values}=JSON.parse(process.argv[2]); \
             console.log(JSON.stringify(values.length>16 ? 999 : values.reduce((a,b)=>a+b,0)));",
        )
        .unwrap();
    }
    let original_digest = source_digest(
        &c.request.original_root,
        c.config.max_files,
        c.config.max_source_bytes,
    )
    .unwrap();
    c.approve(|v| v["source_sha256"] = json!(original_digest));
    let first = verify(&c.config, &c.request).await.unwrap();
    assert_eq!(
        first.state,
        VerificationState::Passed,
        "Node baseline: {first:?}"
    );
    let first_json = serde_json::to_value(&first).unwrap();
    let first_durable: Value =
        serde_json::from_slice(&std::fs::read(c.request.work_dir.join("receipt.json")).unwrap())
            .unwrap();
    assert_eq!(first_json, first_durable);

    c.request.original_entry = PathBuf::from("alternate.cjs");
    c.request.candidate_entry = PathBuf::from("alternate.cjs");
    c.request.work_dir = c.request.work_dir.with_file_name("work-alternate");
    let second = verify(&c.config, &c.request).await.unwrap();
    assert_eq!(
        second.state,
        VerificationState::Passed,
        "Node alternate: {second:?}"
    );
    assert_eq!(
        first.before, second.before,
        "the source trees must be identical between runs"
    );
    let second_json = serde_json::to_value(&second).unwrap();
    let limits = json!({
        "deadline_ms": c.config.deadline_ms,
        "total_deadline_ms": c.config.total_deadline_ms,
        "stdout_bytes": c.config.stdout_bytes,
        "stderr_bytes": c.config.stderr_bytes,
        "heap_mb": c.config.heap_mb,
        "max_files": c.config.max_files,
        "max_source_bytes": c.config.max_source_bytes,
        "max_scenarios": c.config.max_scenarios,
    });
    for (serialized, selected_entry) in [(&first_json, "main.cjs"), (&second_json, "alternate.cjs")]
    {
        assert_eq!(
            serialized["schema_version"], 1,
            "receipt identities require an explicit schema version"
        );
        let identity = &serialized["run_identity"];
        for (field, path) in [
            ("original_root", c.request.original_root.clone()),
            ("candidate_root", c.request.candidate_root.clone()),
            ("protected_root", c.config.protected_root.clone()),
            (
                "original_entry",
                c.request.original_root.join(selected_entry),
            ),
            (
                "candidate_entry",
                c.request.candidate_root.join(selected_entry),
            ),
            ("obligations", c.request.obligations.clone()),
            ("evaluator", c.request.evaluator.clone()),
            ("evidence", c.request.evidence.clone()),
            ("node", c.config.node.clone()),
        ] {
            assert_eq!(
                identity[field],
                json!(std::fs::canonicalize(path).unwrap()),
                "run_identity.{field} must record the canonical selected path"
            );
        }
        assert_eq!(serialized["effective_limits"], limits);
    }
    assert_ne!(
        first_json["run_identity"]["original_entry"],
        second_json["run_identity"]["original_entry"]
    );
    assert_ne!(
        first_json["run_identity"]["candidate_entry"],
        second_json["run_identity"]["candidate_entry"]
    );
}

// Lifecycle regressions are prepared in helpers/reconstruction_lifecycle.rs.
// After the parent adds the documented deterministic test seam, enable them:
#[tokio::test]
async fn comparison_rejects_ineligible_or_uncertain_obligation_pointers_before_execution() {
    for pointer in ["/raw_result", "/normalized_result/observation/value", "/normalized_result/observation/state"] {
        let mut c=Case::new("equivalent.cjs");
        let mut evidence:Value=serde_json::from_slice(&std::fs::read(&c.request.evidence).unwrap()).unwrap();
        evidence["normalized_result"]["observation"]=json!({"state":"unknown","value":42});
        let selected_hash=hash(&serde_json::to_vec(evidence.pointer(pointer).unwrap()).unwrap());
        write(&c.request.evidence,&evidence);
        let evidence_hash=hash(&std::fs::read(&c.request.evidence).unwrap());
        c.approve(|v| {v["evidence_sha256"]=json!(evidence_hash);v["obligations"][0]["evidence_pointer"]=json!(pointer);v["obligations"][0]["evidence_value_sha256"]=json!(selected_hash);});
        assert!(verify(&c.config,&c.request).await.is_err(),"ineligible pointer accepted: {pointer}");
        assert!(!c.request.work_dir.exists());
    }
}

#[path = "helpers/reconstruction_lifecycle.rs"]
mod reconstruction_lifecycle;
