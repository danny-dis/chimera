use ghost_ree::observation::{observe, ObservationConfig};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

struct Fixture {
    _temp: tempfile::TempDir,
    config: ObservationConfig,
}
impl Fixture {
    fn new(script: &str) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("main.cjs"), script).unwrap();
        let probes = temp.path().join("probes.json");
        let bytes = serde_json::to_vec(&json!({"schema":"ghost-ree-public-probes-v1","visibility":"public-discovery","probes":[{"id":"public-0","input":{"value":7,"flag":true}}]})).unwrap();
        fs::write(&probes, &bytes).unwrap();
        let config = ObservationConfig {
            node: PathBuf::from(
                std::env::var_os("GHOST_REE_TEST_NODE")
                    .unwrap_or_else(|| "C:/Users/pc/bin/node.exe".into()),
            ),
            source_sha256: ghost_ree::reconstruction::source_digest(
                &source,
                4096,
                64 * 1024 * 1024,
            )
            .unwrap(),
            source_root: source,
            entry: "main.cjs".into(),
            probes,
            probes_sha256: digest(&bytes),
            output: temp.path().join("capture"),
            trusted_local_execution: true,
            deadline_ms: 30000,
            total_deadline_ms: 300000,
            stdout_bytes: 65536,
            stderr_bytes: 8192,
        };
        assert!(config.node.is_file(), "explicit test Node must exist");
        Self {
            _temp: temp,
            config,
        }
    }
    async fn receipt(&self) -> Value {
        let receipt = observe(&self.config).await.unwrap();
        let value = serde_json::to_value(receipt).unwrap();
        let persisted: Value =
            serde_json::from_slice(&fs::read(self.config.output.join("receipt.json")).unwrap())
                .unwrap();
        assert_eq!(value, persisted);
        value
    }
}

#[tokio::test]
async fn retains_two_exact_public_observations_with_independent_manifest() {
    let fixture =
        Fixture::new("process.stdout.write(process.argv[2]); process.stderr.write('diagnostic');");
    let receipt = fixture.receipt().await;
    assert_eq!(receipt["state"], "complete");
    assert_eq!(receipt["schema"], "ghost-ree-observations-v1");
    assert_eq!(receipt["integrity_verified"], true);
    for field in [
        "builder_executed",
        "operator_approved",
        "general_equivalence",
    ] {
        assert_eq!(receipt[field], false);
    }
    assert_eq!(receipt["trusted_local_execution"], true);
    assert_eq!(receipt["probes"][0]["stable"], true);
    let runs = receipt["probes"][0]["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 2);
    for (repeat, run) in runs.iter().enumerate() {
        assert_eq!(run["exit_code"], 0);
        assert_eq!(run["stdout_file"], format!("0-{repeat}.stdout"));
        assert_eq!(run["stderr_file"], format!("0-{repeat}.stderr"));
        for stream in ["stdout", "stderr"] {
            let bytes = fs::read(
                fixture
                    .config
                    .output
                    .join(run[format!("{stream}_file")].as_str().unwrap()),
            )
            .unwrap();
            assert_eq!(run[format!("{stream}_sha256")], digest(&bytes));
        }
        let actual: Value = serde_json::from_slice(
            &fs::read(fixture.config.output.join(format!("0-{repeat}.stdout"))).unwrap(),
        )
        .unwrap();
        assert_eq!(actual, json!({"value":7,"flag":true}));
    }
    assert_eq!(
        fs::read(fixture.config.output.join("probe-manifest.json")).unwrap(),
        fs::read(&fixture.config.probes).unwrap()
    );
    assert_eq!(receipt["node_sha256"].as_str().unwrap().len(), 64);
    assert_eq!(
        Path::new(receipt["source_root"].as_str().unwrap()),
        fs::canonicalize(&fixture.config.source_root).unwrap()
    );
}

#[tokio::test]
async fn requires_authorization_before_any_filesystem_access() {
    let config = ObservationConfig {
        node: PathBuf::from("missing-node"),
        source_root: PathBuf::from("missing-source"),
        entry: PathBuf::from("main.cjs"),
        probes: PathBuf::from("missing-probes"),
        probes_sha256: "0".repeat(64),
        source_sha256: "0".repeat(64),
        output: PathBuf::from("must-not-create"),
        trusted_local_execution: false,
        deadline_ms: 30000,
        total_deadline_ms: 300000,
        stdout_bytes: 65536,
        stderr_bytes: 8192,
    };
    let error = observe(&config).await.unwrap_err().to_string();
    assert!(error.contains("trusted-local-execution"), "{error}");
    assert!(!config.output.exists());
}

#[tokio::test]
async fn rejects_unknown_duplicate_and_lossy_probe_values_before_output() {
    let bad_manifests = [
        r#"{"schema":"ghost-ree-public-probes-v1","visibility":"public-discovery","unexpected":true,"probes":[{"id":"x","input":{}}]}"#,
        r#"{"schema":"ghost-ree-public-probes-v1","visibility":"public-discovery","probes":[{"id":"x","input":{},"expected":0}]}"#,
        r#"{"schema":"ghost-ree-public-probes-v1","visibility":"public-discovery","probes":[{"id":"x","input":{"a":1,"a":2}}]}"#,
        r#"{"schema":"ghost-ree-public-probes-v1","visibility":"public-discovery","probes":[{"id":"x","input":9007199254740993}]}"#,
        r#"{"schema":"ghost-ree-public-probes-v1","visibility":"public-discovery","probes":[{"id":"x","input":1.5}]}"#,
    ];
    for raw in bad_manifests {
        let mut fixture = Fixture::new("process.stdout.write('{}');");
        fs::write(&fixture.config.probes, raw).unwrap();
        fixture.config.probes_sha256 = digest(raw.as_bytes());
        assert!(observe(&fixture.config).await.is_err(), "accepted {raw}");
        assert!(!fixture.config.output.exists());
    }
}

#[tokio::test]
async fn source_empty_directory_mutation_cannot_claim_verified_integrity() {
    let fixture = Fixture::new(
        "require('node:fs').mkdirSync('added-empty',{recursive:true});process.stdout.write('{}');",
    );
    let receipt = fixture.receipt().await;
    assert_eq!(receipt["state"], "failed");
    assert_eq!(receipt["integrity_verified"], false);
    assert!(receipt["error"].as_str().unwrap().contains("source"));
}

#[tokio::test]
async fn changed_probe_manifest_cannot_claim_verified_integrity() {
    let mut fixture = Fixture::new("process.stdout.write('{}');");
    let path = serde_json::to_string(&fixture.config.probes.to_string_lossy()).unwrap();
    fs::write(
        fixture.config.source_root.join("main.cjs"),
        format!("require('node:fs').writeFileSync({path},'changed');process.stdout.write('{{}}');"),
    )
    .unwrap();
    fixture.config.source_sha256 = ghost_ree::reconstruction::source_digest(
        &fixture.config.source_root,
        4096,
        64 * 1024 * 1024,
    )
    .unwrap();
    let receipt = fixture.receipt().await;
    assert_eq!(receipt["state"], "failed");
    assert_eq!(receipt["integrity_verified"], false);
}

#[tokio::test]
async fn capture_timeout_and_overflow_leave_failed_receipts() {
    for (script, deadline, stdout_bytes) in [
        ("setTimeout(()=>{},10000);", 1, 65536),
        ("process.stdout.write('x'.repeat(1000));", 30000, 16),
    ] {
        let mut fixture = Fixture::new(script);
        fixture.config.deadline_ms = deadline;
        fixture.config.stdout_bytes = stdout_bytes;
        let receipt = fixture.receipt().await;
        assert_eq!(receipt["state"], "failed");
        assert_eq!(receipt["integrity_verified"], false);
        assert!(receipt["error"].is_string());
    }
}

#[tokio::test]
async fn stable_nonzero_exit_is_retained_without_success_claim() {
    let fixture = Fixture::new("process.stderr.write('rejected');process.exitCode=7;");
    let receipt = fixture.receipt().await;
    assert_eq!(receipt["state"], "complete");
    assert_eq!(receipt["probes"][0]["stable"], true);
    for run in receipt["probes"][0]["runs"].as_array().unwrap() {
        assert_eq!(run["exit_code"], 7);
    }
}

#[tokio::test]
async fn differing_outputs_remain_unstable_complete_observations() {
    let fixture = Fixture::new("process.stdout.write(String(process.pid));");
    let receipt = fixture.receipt().await;
    assert_eq!(receipt["state"], "complete");
    assert_eq!(receipt["probes"][0]["stable"], false);
}

#[tokio::test]
async fn child_does_not_inherit_path_or_node_injection_environment() {
    let fixture = Fixture::new("process.stdout.write(JSON.stringify(process.env));");
    let receipt = fixture.receipt().await;
    assert_eq!(receipt["state"], "complete");
    let environment: Value =
        serde_json::from_slice(&fs::read(fixture.config.output.join("0-0.stdout")).unwrap())
            .unwrap();
    for key in environment.as_object().unwrap().keys() {
        assert_eq!(key.to_ascii_lowercase(), "systemroot");
    }
}

#[tokio::test]
async fn pins_collisions_and_traversal_are_rejected_before_execution() {
    for scenario in 0..4 {
        let mut fixture = Fixture::new("require('node:fs').writeFileSync('EXECUTED','bad');");
        match scenario {
            0 => fixture.config.source_sha256 = "0".repeat(64),
            1 => fixture.config.probes_sha256 = "0".repeat(64),
            2 => {
                fs::create_dir(&fixture.config.output).unwrap();
            }
            _ => fixture.config.entry = "../main.cjs".into(),
        }
        assert!(observe(&fixture.config).await.is_err());
        assert!(!fixture.config.source_root.join("EXECUTED").exists());
        if scenario != 2 {
            assert!(!fixture.config.output.exists());
        }
    }
}
