use ghost_ree::{inspect, Config, Request};
use serde_json::{json, Value};
use std::path::PathBuf;
use tempfile::TempDir;

// Controlled fake dispatcher tests. They never establish REA host readiness.
#[cfg(windows)]
#[tokio::test]
async fn verbatim_dispatcher_path_from_server_configuration_is_executable() {
    let mut fixture = Fixture::new("success");
    fixture.config.dispatcher = std::fs::canonicalize(&fixture.config.dispatcher).unwrap();
    let result = inspect(&fixture.config, &fixture.request).await;
    assert!(result.is_ok(), "canonical server dispatcher failed: {result:?}");
}

struct Fixture {
    root: TempDir,
    config: Config,
    request: Request,
}
impl Fixture {
    fn new(mode: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("target");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("main.js"), "export const answer = 42;\n").unwrap();
        let dispatcher = root.path().join("fake-rea.cjs");
        let response = json!({"evidence_id":format!("ev_{}","a".repeat(64)),"operation":"analyze_javascript_application",
            "predicate_type":"rea.javascript-application-analysis","analysis_profile":null,"raw_result":null,
            "provider":{"id":"rea-javascript-application","name":"fake REA","version":"1"},
            "subject":{"digest":{"sha256":"b".repeat(64)},"local_path":std::fs::canonicalize(&target).unwrap(),"format":"directory"},
            "confidence":"derived","authority":"shipped-artifact","limitations":["Synthetic test only"],
            "normalized_result":{"input_path":std::fs::canonicalize(&target).unwrap(),"format":"directory",
                "root_artifact_sha256":"b".repeat(64),"integrity_contradictions":[],"statistics":{},"limitations":[],
                "graph":{"schema":"JavaScriptApplicationGraph","nodes":[],"edges":[],"coverage":{"status":"unknown","truncated":false,"omitted_count":null,"limits":[]}}}});
        let script = format!(
            r#"const mode={mode:?};
const args=process.argv.slice(2);
if(process.env.REE_TEST_SECRET || process.env.NODE_OPTIONS) {{ console.error('inherited forbidden env'); process.exit(9); }}
if(args[0]==='--version') {{ console.log(mode==='version'?'9.9.9':'6.4.0'); }}
else if(args.includes('--help')) {{ console.log('analyze-javascript-application --max-heap-mb --analysis-timeout-ms --integrity-policy --artifact-format'); }}
else if(mode==='deadline') {{ setTimeout(()=>console.log('too late'),10000); }}
else if(mode==='overflow') {{ process.stdout.write('x'.repeat(100000)); }}
else if(mode==='nonzero') {{ console.log(JSON.stringify({response})); console.error('fixture failure'); process.exitCode=7; }}
else if(mode==='malformed') {{ console.log('{{invalid'); }}
else if(mode==='mutate-dir') {{ require('node:fs').mkdirSync(args[1]+'/new-empty'); console.log(JSON.stringify({response})); }}
else if(mode==='mutate-file') {{ require('node:fs').appendFileSync(args[1]+'/main.js','// changed'); console.log(JSON.stringify({response})); }}
else {{ console.log(JSON.stringify({response})); console.error('fixture progress'); }}
"#,
            response = response
        );
        std::fs::write(&dispatcher, script).unwrap();
        let output = std::process::Command::new("node")
            .args(["-p", "process.execPath"])
            .output()
            .unwrap();
        assert!(output.status.success());
        let node = PathBuf::from(String::from_utf8(output.stdout).unwrap().trim());
        let config = Config {
            node,
            dispatcher,
            expected_version: "6.4.0".into(),
            deadline_ms: 5000,
            stdout_bytes: 1048576,
            stderr_bytes: 65536,
            heap_mb: 128,
            max_files: 64,
            max_input_bytes: 1048576,
        };
        let request = Request {
            allowed_root: root.path().to_path_buf(),
            target,
            output: root.path().join("receipt"),
            trusted_local: true,
        };
        Self {
            root,
            config,
            request,
        }
    }
    fn receipt(&self) -> Value {
        serde_json::from_slice(&std::fs::read(self.request.output.join("manifest.json")).unwrap())
            .unwrap()
    }
}
#[tokio::test]
async fn rejects_scope_and_missing_authorization_before_publication() {
    let mut f = Fixture::new("success");
    f.request.trusted_local = false;
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert!(!f.request.output.exists());
    f.request.trusted_local = true;
    f.request.allowed_root = f.request.target.join("missing");
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert!(!f.request.output.exists());
}
#[tokio::test]
async fn retains_raw_bytes_report_and_explicit_unknown_coverage() {
    let f = Fixture::new("success");
    let report = inspect(&f.config, &f.request).await.unwrap();
    assert_eq!(report.coverage["status"], "unknown");
    assert!(!report.runtime_verified);
    assert_eq!(f.receipt()["state"], "complete");
    assert_eq!(f.receipt()["analysis_capture"], "file-streamed");
    assert_eq!(f.receipt()["cleanup"], "guarded-not-independently-verified");
    assert!(f.request.output.join("analysis.stdout").is_file());
    assert!(f.request.output.join("report.json").is_file());
    assert_eq!(
        std::fs::read_to_string(f.request.target.join("main.js")).unwrap(),
        "export const answer = 42;\n"
    );
}
#[tokio::test]
async fn nonzero_and_malformed_results_retain_failure_not_success() {
    for mode in ["nonzero", "malformed", "version"] {
        let f = Fixture::new(mode);
        assert!(inspect(&f.config, &f.request).await.is_err(), "{mode}");
        assert_eq!(f.receipt()["state"], "failed");
        assert!(!f.request.output.join("report.json").exists());
    }
}
#[tokio::test]
async fn output_overflow_and_deadline_fail_closed() {
    let mut f = Fixture::new("overflow");
    f.config.stdout_bytes = 4096;
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert_eq!(f.receipt()["state"], "failed");
    let mut f = Fixture::new("deadline");
    f.config.deadline_ms = 1000;
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert_eq!(f.receipt()["state"], "failed");
}
#[tokio::test]
async fn output_collision_and_output_inside_target_are_rejected() {
    let mut f = Fixture::new("success");
    f.request.output = f.request.target.join("evidence");
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert!(!f.request.output.exists());
    f.request.output = f.root.path().join("existing");
    std::fs::create_dir(&f.request.output).unwrap();
    std::fs::write(f.request.output.join("keep"), "untouched").unwrap();
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert_eq!(
        std::fs::read_to_string(f.request.output.join("keep")).unwrap(),
        "untouched"
    );
}
#[tokio::test]
async fn invalid_limits_and_input_quotas_reject_before_provider() {
    let mut f = Fixture::new("success");
    f.config.stdout_bytes = 0;
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert!(!f.request.output.exists());
    f.config.stdout_bytes = 1048576;
    f.config.max_input_bytes = 1;
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert!(!f.request.output.exists());
}
#[tokio::test]
async fn secrets_and_node_options_are_not_inherited() {
    // This test runs serially with the suite; guard removal even on failed result.
    let f = Fixture::new("success");
    std::env::set_var("REE_TEST_SECRET", "synthetic-secret");
    std::env::set_var("NODE_OPTIONS", "--require=nonexistent-forbidden-module");
    let result = inspect(&f.config, &f.request).await;
    std::env::remove_var("REE_TEST_SECRET");
    std::env::remove_var("NODE_OPTIONS");
    assert!(result.is_ok(), "{result:?}");
}
#[tokio::test]
async fn persistent_file_and_empty_directory_mutations_fail() {
    for mode in ["mutate-dir", "mutate-file"] {
        let f = Fixture::new(mode);
        assert!(
            inspect(&f.config, &f.request).await.is_err(),
            "{mode} mutation accepted"
        );
        assert_eq!(f.receipt()["state"], "failed");
        assert!(!f.request.output.join("report.json").exists());
    }
}
#[tokio::test]
async fn existing_but_outside_scope_target_is_rejected() {
    let mut f = Fixture::new("success");
    let authorized = f.root.path().join("authorized");
    std::fs::create_dir(&authorized).unwrap();
    f.request.allowed_root = authorized;
    assert!(inspect(&f.config, &f.request).await.is_err());
    assert!(!f.request.output.exists());
}
