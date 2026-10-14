use ghost_ree::factory::{inspect_in_factory, verify_investigation, FactoryRequest};
use ghost_ree::Config;
use serde_json::{json, Value};
use std::path::PathBuf;

fn config(root: &std::path::Path) -> Config {
    Config {
        node: root.join("missing-node.exe"),
        dispatcher: root.join("rea.cjs"),
        expected_version: "6.4.0".into(),
        deadline_ms: 10000,
        stdout_bytes: 1048576,
        stderr_bytes: 65536,
        heap_mb: 128,
        max_files: 64,
        max_input_bytes: 1048576,
    }
}

struct Fixture {
    root: tempfile::TempDir,
    config: Config,
    request: FactoryRequest,
}
impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("factory");
        let target = root.path().join("target");
        std::fs::create_dir(&repo).unwrap();
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("main.js"), "export const x = 1;").unwrap();
        std::fs::write(root.path().join("rea.cjs"), "// no execution").unwrap();
        let config = config(root.path());
        let request = FactoryRequest {
            repo,
            allowed_root: root.path().into(),
            target,
            trusted_local: true,
        };
        Self {
            root,
            config,
            request,
        }
    }
    fn id(&self) -> ghost_core::ids::JobId {
        let logs: Vec<PathBuf> = std::fs::read_dir(self.request.repo.join(".ghost/runs"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
            .collect();
        assert_eq!(logs.len(), 1);
        logs[0]
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap()
    }
    fn synthetic_provider(&mut self, wait: bool) {
        let output = std::process::Command::new("node")
            .args(["-p", "process.execPath"])
            .output()
            .unwrap();
        assert!(output.status.success());
        self.config.node = String::from_utf8(output.stdout).unwrap().trim().into();
        let path = std::fs::canonicalize(&self.request.target).unwrap();
        let response = json!({"evidence_id":format!("ev_{}", "a".repeat(64)),
            "operation":"analyze_javascript_application", "predicate_type":"rea.javascript-application-analysis",
            "provider":{"id":"rea-javascript-application","name":"Synthetic only","version":"1"},
            "analysis_profile":null,"raw_result":null,"authority":"shipped-artifact","confidence":"derived",
            "subject":{"local_path":path,"format":"directory","digest":{"sha256":"b".repeat(64)}},
            "limitations":["Synthetic fixture; no live REA readiness claim"],
            "normalized_result":{"input_path":path,"format":"directory","root_artifact_sha256":"b".repeat(64),
            "integrity_contradictions":[],"limitations":[],"graph":{"schema":"JavaScriptApplicationGraph","nodes":[],"edges":[],
            "coverage":{"status":"unknown","truncated":false,"omitted_count":null,"limits":[]}}}});
        std::fs::write(&self.config.dispatcher, format!(r#"
const fs=require('node:fs'), args=process.argv.slice(2);
if(args[0]==='--version') console.log('6.4.0');
else if(args.includes('--help')) console.log('analyze-javascript-application --max-heap-mb --analysis-timeout-ms --integrity-policy --artifact-format');
else {{
  fs.writeFileSync({marker:?}, 'ready');
  if({wait}) setTimeout(()=>console.log(JSON.stringify({response})),60000);
  else console.log(JSON.stringify({response}));
}}
"#, marker=self.root.path().join("analysis-ready").to_str().unwrap(), wait=wait, response=response)).unwrap();
    }
}

#[tokio::test]
async fn factory_failure_is_replayable_without_rerunning_provider() {
    let f = Fixture::new();
    let result = inspect_in_factory(&f.config, &f.request, Box::pin(std::future::pending())).await;
    assert!(result.is_err());
    let id = f.id();
    let receipt = verify_investigation(&f.request.repo, id).unwrap();
    let value: Value = serde_json::to_value(&receipt).unwrap();
    assert_eq!(value["state"], "failed");
    assert_eq!(value["runtime_verified"], false);
    assert!(value["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["name"] == "manifest.json"));
    let log = std::fs::read_to_string(&receipt.run_log).unwrap();
    assert!(log.contains("investigation_finished"));
    assert!(!log.contains("run_finished"));
    std::fs::write(receipt.evidence_dir.join("manifest.json"), "{}").unwrap();
    assert!(verify_investigation(&f.request.repo, id).is_err());
}

#[cfg(windows)]
#[tokio::test]
async fn windows_cased_record_directory_cannot_be_inside_target() {
    let mut f = Fixture::new();
    let ghost = f.request.repo.join(".GHOST");
    std::fs::create_dir_all(ghost.join("runs")).unwrap();
    f.request.target = ghost.clone();
    assert!(
        inspect_in_factory(&f.config, &f.request, Box::pin(std::future::pending()))
            .await
            .is_err()
    );
    assert_eq!(
        std::fs::read_dir(ghost.join("runs")).unwrap().count(),
        0,
        "Factory wrote evidence/run log inside case-insensitive target"
    );
}

#[cfg(windows)]
#[tokio::test]
async fn windows_cased_record_directory_with_missing_runs_is_rejected_without_creation() {
    let mut f = Fixture::new();
    let ghost = f.request.repo.join(".GHOST");
    std::fs::create_dir(&ghost).unwrap();
    f.request.target = ghost.clone();
    assert!(
        inspect_in_factory(&f.config, &f.request, Box::pin(std::future::pending()))
            .await
            .is_err()
    );
    assert!(!ghost.join("runs").exists());
    assert_eq!(std::fs::read_dir(ghost).unwrap().count(), 0);
}

#[cfg(windows)]
#[tokio::test]
async fn failed_final_manifest_publication_is_explicit_and_replayable() {
    let mut f = Fixture::new();
    f.synthetic_provider(false);
    // Reuse this fixture's ordinary file permissions instead of broadly clearing readonly.
    let cleanup_permissions = std::fs::metadata(&f.config.dispatcher)
        .unwrap()
        .permissions();
    let script = std::fs::read_to_string(&f.config.dispatcher).unwrap();
    let script = script.replace("fs.writeFileSync(", "fs.chmodSync(require('node:path').join(process.cwd(),'..','manifest.json'),0o444); fs.writeFileSync(");
    std::fs::write(&f.config.dispatcher, script).unwrap();
    assert!(
        inspect_in_factory(&f.config, &f.request, Box::pin(std::future::pending()))
            .await
            .is_err()
    );
    let id = f.id();
    let receipt = verify_investigation(&f.request.repo, id);
    // Restore our temporary fixture's read-only file so TempDir can clean it up.
    let manifest = f
        .request
        .repo
        .join(".ghost/runs")
        .join(format!("{id}.ree/manifest.json"));
    std::fs::set_permissions(manifest, cleanup_permissions).unwrap();
    let value = serde_json::to_value(receipt.unwrap()).unwrap();
    assert_eq!(value["state"], "publication_failed");
    assert_eq!(value["runtime_verified"], false);
}

#[tokio::test]
async fn factory_authorization_and_record_placement_fail_before_writes() {
    let mut f = Fixture::new();
    f.request.trusted_local = false;
    assert!(
        inspect_in_factory(&f.config, &f.request, Box::pin(std::future::pending()))
            .await
            .is_err()
    );
    assert!(!f.request.repo.join(".ghost").exists());
    f.request.trusted_local = true;
    f.request.target = f.request.repo.clone();
    assert!(
        inspect_in_factory(&f.config, &f.request, Box::pin(std::future::pending()))
            .await
            .is_err()
    );
    assert!(!f.request.repo.join(".ghost").exists());
}

async fn await_analysis(marker: PathBuf) {
    tokio::time::timeout(std::time::Duration::from_secs(20), async {
        while !marker.exists() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("synthetic analysis never started");
}

#[tokio::test]
async fn controller_cancellation_retains_non_success_terminal_receipt() {
    let mut f = Fixture::new();
    f.synthetic_provider(true);
    let marker = f.root.path().join("analysis-ready");
    assert!(inspect_in_factory(
        &f.config,
        &f.request,
        Box::pin(await_analysis(marker.clone()))
    )
    .await
    .is_err());
    assert!(marker.is_file());
    let receipt = verify_investigation(&f.request.repo, f.id()).unwrap();
    assert_eq!(
        serde_json::to_value(&receipt).unwrap()["state"],
        "cancelled"
    );
    assert!(!receipt.evidence_dir.join("report.json").exists());
    assert!(!receipt.runtime_verified);
}

#[tokio::test]
async fn dropped_controller_operation_stays_unresolved_after_restart() {
    let mut f = Fixture::new();
    f.synthetic_provider(true);
    let marker = f.root.path().join("analysis-ready");
    let mut operation = Box::pin(inspect_in_factory(
        &f.config,
        &f.request,
        Box::pin(std::future::pending()),
    ));
    tokio::select! {
        result = &mut operation => panic!("unexpected terminal result: {result:?}"),
        _ = await_analysis(marker) => {},
    }
    drop(operation);
    assert!(verify_investigation(&f.request.repo, f.id()).is_err());
    let manifest = f
        .request
        .repo
        .join(".ghost/runs")
        .join(format!("{}.ree/manifest.json", f.id()));
    let m: Value = serde_json::from_slice(&std::fs::read(manifest).unwrap()).unwrap();
    assert_eq!(m["state"], "started");
}

#[tokio::test]
async fn tampered_reports_and_canonical_bytes_are_refused() {
    let mut f = Fixture::new();
    f.synthetic_provider(false);
    let receipt = inspect_in_factory(&f.config, &f.request, Box::pin(std::future::pending()))
        .await
        .unwrap();
    for (name, bytes) in [
        ("report.json", b"{}".to_vec()),
        ("report.json", vec![b'x'; 300000]),
        ("analysis.stdout", b"{}".to_vec()),
    ] {
        let path = receipt.evidence_dir.join(name);
        let original = std::fs::read(&path).unwrap();
        std::fs::write(&path, bytes).unwrap();
        assert!(
            verify_investigation(&f.request.repo, receipt.investigation_id).is_err(),
            "tamper accepted: {name}"
        );
        std::fs::write(path, original).unwrap();
    }
}

#[tokio::test]
async fn complete_factory_receipt_reopens_report_and_retains_unknowns() {
    let mut f = Fixture::new();
    f.synthetic_provider(false);
    let receipt = inspect_in_factory(&f.config, &f.request, Box::pin(std::future::pending()))
        .await
        .unwrap();
    let value: Value = serde_json::to_value(receipt).unwrap();
    assert_eq!(value["state"], "complete");
    assert_eq!(value["report"]["coverage"]["status"], "unknown");
    assert_eq!(value["report"]["runtime_verified"], false);
    let id = value["investigation_id"].as_str().unwrap().parse().unwrap();
    std::fs::remove_file(&f.config.dispatcher).unwrap();
    assert_eq!(
        serde_json::to_value(verify_investigation(&f.request.repo, id).unwrap()).unwrap()["report"]
            ["coverage"]["status"],
        "unknown"
    );
}
