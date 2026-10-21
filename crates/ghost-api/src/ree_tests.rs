//! Synthetic protocol fixtures only: these tests do not qualify a live REA provider.
use crate::ree::ReeConfig;
use crate::scheduler_config::ExecutionSpec;
use crate::{create_router, AppState, Scheduler, SchedulerConfig};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use ghost_core::{
    ids::JobId,
    job::{Job, JobStatus, JobType},
    ports::JobStore,
};
use ghost_runtime::{FileJobStore, InMemoryEventBus, LocalProcessExecutor, LocalWorkspaceManager};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{atomic::Ordering, Arc},
};
use tower::ServiceExt;

// Reuse the existing durable fault store and bounded async helpers, not another store.
use super::regression_support;
use regression_support::{within, FaultStore};

struct Fixture {
    root: tempfile::TempDir,
    ree: Arc<ReeConfig>,
    marker: PathBuf,
}
impl Fixture {
    fn new(wait: bool) -> Self {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("target");
        let record_root = root.path().join("factory");
        std::fs::create_dir(&target).unwrap();
        std::fs::create_dir(&record_root).unwrap();
        std::fs::write(target.join("main.js"), "export const x = 1;\n").unwrap();
        let node = std::process::Command::new("node")
            .args(["-p", "process.execPath"])
            .output()
            .unwrap();
        assert!(node.status.success());
        let marker = root.path().join("analysis-ready");
        let canonical = std::fs::canonicalize(&target).unwrap();
        let response = json!({"evidence_id":format!("ev_{}", "a".repeat(64)),
            "operation":"analyze_javascript_application", "predicate_type":"rea.javascript-application-analysis",
            "provider":{"id":"rea-javascript-application","name":"Synthetic only","version":"1"},
            "analysis_profile":null,"raw_result":null,"authority":"shipped-artifact","confidence":"derived",
            "subject":{"local_path":canonical,"format":"directory","digest":{"sha256":"b".repeat(64)}},
            "limitations":["Synthetic fixture; no live REA qualification"],
            "normalized_result":{"input_path":canonical,"format":"directory","root_artifact_sha256":"b".repeat(64),
            "integrity_contradictions":[],"limitations":[],"graph":{"schema":"JavaScriptApplicationGraph","nodes":[],"edges":[],
            "coverage":{"status":"unknown","truncated":false,"omitted_count":null,"limits":[]}}}});
        let dispatcher = root.path().join("fake-rea.cjs");
        std::fs::write(&dispatcher, format!(r#"
const fs=require('node:fs'), args=process.argv.slice(2);
if(args[0]==='--version') console.log('6.4.0');
else if(args.includes('--help')) console.log('analyze-javascript-application --max-heap-mb --analysis-timeout-ms --integrity-policy --artifact-format');
else {{ fs.writeFileSync({marker}, 'ready');
if({wait}) setTimeout(()=>console.log(JSON.stringify({response})),60000);
else console.log(JSON.stringify({response})); }}
"#, marker=json!(marker), wait=wait, response=response)).unwrap();
        let provider = Arc::new(ghost_ree::Config {
            node: String::from_utf8(node.stdout).unwrap().trim().into(),
            dispatcher,
            expected_version: "6.4.0".into(),
            deadline_ms: 10000,
            stdout_bytes: 1048576,
            stderr_bytes: 65536,
            heap_mb: 128,
            max_files: 64,
            max_input_bytes: 1048576,
        });
        let ree = Arc::new(ReeConfig {
            provider,
            allowed_root: root.path().into(),
            record_root,
        });
        Self { root, ree, marker }
    }
    fn input(&self) -> Value {
        json!({"target":"target", "trusted_local":true})
    }
    fn scheduler(&self, store: Arc<dyn JobStore + Send + Sync>) -> Arc<Scheduler> {
        Scheduler::new_with_ree_config(
            store,
            Arc::new(LocalWorkspaceManager::new(
                self.root.path().join("workspaces"),
            )),
            Arc::new(InMemoryEventBus::new(32)),
            SchedulerConfig::enabled_with_bounds(1, 4, self.root.path().join("runs")).unwrap(),
            Some(self.ree.clone()),
        )
    }
    fn state(
        &self,
        store: Arc<dyn JobStore + Send + Sync>,
        scheduler: Option<Arc<Scheduler>>,
    ) -> AppState {
        let state = AppState::new(
            Arc::new(LocalWorkspaceManager::new(
                self.root.path().join("workspaces"),
            )),
            Arc::new(LocalProcessExecutor::new()),
            Arc::new(InMemoryEventBus::new(32)),
            store,
        );
        match scheduler {
            Some(s) => state.with_scheduler(s).unwrap(),
            None => state,
        }
    }
    async fn ready(&self) {
        within(async {
            while !self.marker.is_file() {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await;
    }
}
fn request(input: Value, token: Option<&str>) -> Request<Body> {
    let mut req = Request::builder()
        .method("POST")
        .uri("/api/v1/jobs")
        .header("content-type", "application/json");
    if let Some(token) = token {
        req = req.header("authorization", format!("Bearer {token}"));
    }
    req.body(Body::from(
        json!({"type":"inspect_static","input":input}).to_string(),
    ))
    .unwrap()
}
// inspect() captures node-version, rea-version, readiness and analysis serially.
// Each retains the configured provider deadline; preserve the original 20s
// allowance for scheduling/persistence instead of charging captures against it.
fn inspection_terminal_budget_ms(provider_deadline_ms: u64) -> u64 {
    provider_deadline_ms
        .checked_mul(4)
        .and_then(|capture_budget| capture_budget.checked_add(20_000))
        .expect("test inspection aggregate budget overflow")
}

#[test]
fn inspection_terminal_budget_covers_sequential_captures_and_original_margin() {
    assert_eq!(inspection_terminal_budget_ms(10_000), 60_000);
    assert_eq!(inspection_terminal_budget_ms(1_000), 24_000);
}

async fn terminal(store: &Arc<dyn JobStore + Send + Sync>, id: JobId, fixture: &Fixture) -> Job {
    let budget_ms = inspection_terminal_budget_ms(fixture.ree.provider.deadline_ms);
    crate::scheduler::wait_for_terminal(store, id, budget_ms)
        .await
        .unwrap_or_else(|| {
            panic!("static job did not terminate within test aggregate budget {budget_ms}ms")
        })
}

#[test]
fn ree_admission_is_strict_server_scoped_and_not_a_builder_spec() {
    let f = Fixture::new(false);
    let store = Arc::new(FileJobStore::new(f.root.path().join("jobs")));
    let scheduler = f.scheduler(store);
    assert!(scheduler
        .validate_admission(JobType::InspectStatic, &f.input())
        .is_ok());
    assert!(scheduler
        .validate_admission(
            JobType::InspectStatic,
            &json!({"target":f.root.path().join("target"),"trusted_local":true})
        )
        .is_ok());
    for input in [
        json!({}),
        json!({"target":"target","trusted_local":false}),
        json!({"target":"target","trusted_local":"true"}),
        json!({"target":"../outside","trusted_local":true}),
    ] {
        assert!(scheduler
            .validate_admission(JobType::InspectStatic, &input)
            .is_err());
    }
    for key in [
        "node",
        "dispatcher",
        "worker_program",
        "repo",
        "allowed_root",
        "record_root",
        "test_cmd",
        "output",
        "runtime",
    ] {
        let mut input = f.input();
        input[key] = json!("client-controlled");
        assert!(
            scheduler
                .validate_admission(JobType::InspectStatic, &input)
                .is_err(),
            "accepted {key}"
        );
    }
    assert!(ExecutionSpec::parse(JobType::InspectStatic, &f.input()).is_err());
    assert!(!f.ree.record_root.join(".ghost").exists());
}

async fn assert_record_overlap_rejected(ghost_name: &str, runs_present: bool, target_runs: bool) {
    let f = Fixture::new(false);
    let ghost = f.ree.record_root.join(ghost_name);
    std::fs::create_dir(&ghost).unwrap();
    let runs = ghost.join("runs");
    if runs_present {
        std::fs::create_dir(&runs).unwrap();
    }
    let target = if target_runs { &runs } else { &ghost };
    let store = Arc::new(FileJobStore::new(f.root.path().join("jobs")));
    let scheduler = f.scheduler(store.clone());
    let response = create_router(f.state(store.clone(), Some(scheduler)))
        .oneshot(request(json!({"target":target,"trusted_local":true}), None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(response.into_body(), 65536)
        .await
        .unwrap();
    assert!(String::from_utf8_lossy(&body).contains("Factory records cannot be inside target"));
    assert!(store.list().await.unwrap().is_empty());
    assert_eq!(runs.exists(), runs_present, "admission created runs");
    if runs_present {
        assert_eq!(std::fs::read_dir(&runs).unwrap().count(), 0);
    }
    assert!(!f.marker.exists());
    assert!(!f.root.path().join("workspaces").exists());
}

#[tokio::test]
async fn ree_boundary_rejects_ghost_target_without_creating_runs() {
    assert_record_overlap_rejected(".ghost", false, false).await;
}

#[tokio::test]
async fn ree_boundary_rejects_existing_ghost_and_runs_targets() {
    assert_record_overlap_rejected(".ghost", true, false).await;
    assert_record_overlap_rejected(".ghost", true, true).await;
}

#[cfg(windows)]
#[tokio::test]
async fn ree_boundary_rejects_uppercase_ghost_without_creating_runs() {
    assert_record_overlap_rejected(".GHOST", false, false).await;
}

#[cfg(windows)]
#[tokio::test]
async fn ree_boundary_rejects_existing_uppercase_ghost_and_runs_targets() {
    assert_record_overlap_rejected(".GHOST", true, false).await;
    assert_record_overlap_rejected(".GHOST", true, true).await;
}

#[tokio::test]
async fn ree_boundary_disjoint_admission_does_not_create_records() {
    let f = Fixture::new(false);
    let store = Arc::new(FileJobStore::new(f.root.path().join("jobs")));
    let scheduler = f.scheduler(store.clone());
    let response = create_router(f.state(store.clone(), Some(scheduler)))
        .oneshot(request(f.input(), None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(store.list().await.unwrap().len(), 1);
    assert!(!f.ree.record_root.join(".ghost").exists());
    assert!(!f.marker.exists());
}

#[tokio::test]
async fn ree_api_requires_operational_config_never_legacy_pending() {
    let f = Fixture::new(false);
    for attach in [false, true] {
        let store = Arc::new(FileJobStore::new(f.root.path().join(if attach {
            "jobs2"
        } else {
            "jobs1"
        })));
        let mut state = f.state(store.clone(), None);
        if attach {
            state = state
                .with_scheduler(regression_support::configured(f.root.path(), store.clone()))
                .unwrap();
        }
        let response = create_router(state)
            .oneshot(request(f.input(), None))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(store.list().await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn ree_api_auth_overrides_and_no_workspace_side_effect() {
    let f = Fixture::new(false);
    let store = Arc::new(FileJobStore::new(f.root.path().join("jobs")));
    let scheduler = f.scheduler(store.clone());
    let app = create_router(
        f.state(store.clone(), Some(scheduler))
            .with_api_token("server-token")
            .unwrap(),
    );
    for token in [None, Some("wrong")] {
        assert_eq!(
            app.clone()
                .oneshot(request(f.input(), token))
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
    }
    let mut override_input = f.input();
    override_input["dispatcher"] = json!("evil.cjs");
    assert_eq!(
        app.clone()
            .oneshot(request(override_input, Some("server-token")))
            .await
            .unwrap()
            .status(),
        StatusCode::BAD_REQUEST
    );
    assert!(store.list().await.unwrap().is_empty());
    let response = app
        .oneshot(request(f.input(), Some("server-token")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(store.list().await.unwrap().len(), 1);
    assert!(
        !f.root.path().join("workspaces").exists(),
        "static admission created builder workspace"
    );
}

#[tokio::test]
async fn ree_static_success_is_durable_inspected_not_builder_pass() {
    let f = Fixture::new(false);
    let store: Arc<dyn JobStore + Send + Sync> =
        Arc::new(FileJobStore::new(f.root.path().join("jobs")));
    let scheduler = f.scheduler(store.clone());
    let job = Job::new(JobType::InspectStatic, f.input());
    store.create(&job).await.unwrap();
    scheduler.start().await.unwrap();
    let stored = terminal(&store, job.id, &f).await;
    scheduler.shutdown().await;
    assert_eq!(stored.status, JobStatus::Succeeded, "{:?}", stored.error);
    let result = stored.result.unwrap();
    assert_eq!(result["kind"], "static_inspection");
    assert_eq!(result["investigation_state"], "inspected");
    assert_eq!(result["runtime_verified"], false);
    for key in ["verdict", "patch", "branch", "worktree"] {
        assert!(result.get(key).is_none(), "builder claim: {key}");
    }
    let receipt = ghost_ree::factory::verify_investigation(&f.ree.record_root, job.id).unwrap();
    assert_eq!(receipt.investigation_id, job.id);
    assert!(!receipt.runtime_verified);
    assert!(!f.root.path().join("workspaces").exists());
    assert_eq!(store.get(job.id).await.unwrap().result, Some(result));
}

#[tokio::test]
async fn ree_late_success_loses_to_cancel_cas() {
    let f = Fixture::new(false);
    let fault = Arc::new(FaultStore::new(f.root.path()));
    fault.finalize_faults.store(1, Ordering::SeqCst);
    fault.cancel_on_fault.store(true, Ordering::SeqCst);
    let store: Arc<dyn JobStore + Send + Sync> = fault;
    let scheduler = f.scheduler(store.clone());
    let job = Job::new(JobType::InspectStatic, f.input());
    store.create(&job).await.unwrap();
    scheduler.start().await.unwrap();
    assert_eq!(
        terminal(&store, job.id, &f).await.status,
        JobStatus::Cancelled
    );
    scheduler.shutdown().await;
    assert_eq!(
        store.get(job.id).await.unwrap().status,
        JobStatus::Cancelled
    );
}

#[tokio::test]
async fn ree_running_cancel_reaches_provider_and_retains_cancelled_record() {
    let f = Fixture::new(true);
    let store: Arc<dyn JobStore + Send + Sync> =
        Arc::new(FileJobStore::new(f.root.path().join("jobs")));
    let scheduler = f.scheduler(store.clone());
    let job = Job::new(JobType::InspectStatic, f.input());
    store.create(&job).await.unwrap();
    scheduler.start().await.unwrap();
    f.ready().await;
    assert!(scheduler.request_cancel(job.id).await.unwrap());
    scheduler.shutdown().await;
    assert_eq!(
        store.get(job.id).await.unwrap().status,
        JobStatus::Cancelled
    );
    let receipt = ghost_ree::factory::verify_investigation(&f.ree.record_root, job.id).unwrap();
    assert_eq!(serde_json::to_value(receipt).unwrap()["state"], "cancelled");
}

#[tokio::test]
async fn ree_orphan_restart_never_success_or_reexecutes_provider() {
    let f = Fixture::new(false);
    let store: Arc<dyn JobStore + Send + Sync> =
        Arc::new(FileJobStore::new(f.root.path().join("jobs")));
    let scheduler = f.scheduler(store.clone());
    let mut job = Job::new(JobType::InspectStatic, f.input());
    job.mark_running();
    store.create(&job).await.unwrap();
    scheduler.start().await.unwrap();
    let stored = store.get(job.id).await.unwrap();
    scheduler.shutdown().await;
    assert_eq!(stored.status, JobStatus::Failed);
    assert!(stored.error.unwrap().contains("interrupted"));
    assert!(!f.marker.exists());
    assert!(!f.ree.record_root.join(".ghost").exists());
}

#[tokio::test]
async fn ree_cancelled_job_retains_inspection_shaped_evidence_for_both_record_layouts() {
    for coincide in [false, true] {
        let f = Fixture::new(true);
        let store: Arc<dyn JobStore + Send + Sync> =
            Arc::new(FileJobStore::new(f.root.path().join("jobs")));
        let runs = if coincide {
            f.ree.record_root.join(".ghost/runs")
        } else {
            f.root.path().join("builder-runs")
        };
        let scheduler = Scheduler::new_with_ree_config(
            store.clone(),
            Arc::new(LocalWorkspaceManager::new(f.root.path().join("workspaces"))),
            Arc::new(InMemoryEventBus::new(32)),
            SchedulerConfig::enabled_with_bounds(1, 4, runs).unwrap(),
            Some(f.ree.clone()),
        );
        let job = Job::new(JobType::InspectStatic, f.input());
        store.create(&job).await.unwrap();
        scheduler.start().await.unwrap();
        f.ready().await;
        assert!(scheduler.request_cancel(job.id).await.unwrap());
        scheduler.shutdown().await;
        let stored = store.get(job.id).await.unwrap();
        assert_eq!(stored.status, JobStatus::Cancelled);
        let result = stored
            .result
            .expect("cancelled inspection must retain its typed evidence reference");
        assert_eq!(result["kind"], "static_inspection");
        assert_eq!(result["runtime_verified"], false);
        for key in ["verdict", "patch", "branch", "worktree"] {
            assert!(
                result.get(key).is_none(),
                "builder-shaped cancellation result: {key}"
            );
        }
        assert_eq!(result["receipt"]["state"], "cancelled");
    }
}

#[tokio::test]
async fn ree_failed_job_retains_verified_inspection_receipt() {
    let f = Fixture::new(false);
    let dispatcher = &f.ree.provider.dispatcher;
    let script = std::fs::read_to_string(dispatcher).unwrap();
    std::fs::write(
        dispatcher,
        script.replace(
            "else console.log(JSON.stringify(",
            "else process.exit(7); console.log(JSON.stringify(",
        ),
    )
    .unwrap();
    let store: Arc<dyn JobStore + Send + Sync> =
        Arc::new(FileJobStore::new(f.root.path().join("jobs")));
    let scheduler = f.scheduler(store.clone());
    let job = Job::new(JobType::InspectStatic, f.input());
    store.create(&job).await.unwrap();
    scheduler.start().await.unwrap();
    let stored = terminal(&store, job.id, &f).await;
    scheduler.shutdown().await;
    assert_eq!(stored.status, JobStatus::Failed);
    let result = stored
        .result
        .expect("provider failure must retain its verified inspection receipt");
    assert_eq!(result["kind"], "static_inspection");
    assert_eq!(result["investigation_state"], "failed");
    assert_eq!(result["runtime_verified"], false);
    assert_eq!(result["receipt"]["state"], "failed");
    assert!(result["receipt"]["report"].is_null());
    assert!(result["receipt"]["evidence_id"].is_null());
    assert!(result.get("verdict").is_none());
    assert_eq!(
        result["receipt"],
        serde_json::to_value(
            ghost_ree::factory::verify_investigation(&f.ree.record_root, job.id).unwrap()
        )
        .unwrap()
    );
}

#[tokio::test]
async fn ree_interrupted_without_receipt_is_unresolved_not_a_builder_failure() {
    let f = Fixture::new(false);
    let fault = Arc::new(FaultStore::new(f.root.path()));
    fault.read_faults.store(6, Ordering::SeqCst);
    let store: Arc<dyn JobStore + Send + Sync> = fault.clone();
    let scheduler = f.scheduler(store.clone());
    let job = Job::new(JobType::InspectStatic, f.input());
    store.create(&job).await.unwrap();
    scheduler.start().await.unwrap();
    let stored = within(async {
        loop {
            let current = fault.inner.get(job.id).await.unwrap();
            if current.status.is_terminal() {
                break current;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await;
    scheduler.shutdown().await;
    assert_eq!(stored.status, JobStatus::Failed);
    let result = stored.result.unwrap();
    assert_eq!(result["kind"], "static_inspection");
    assert_eq!(result["investigation_state"], "unresolved");
    assert_eq!(result["runtime_verified"], false);
    assert_eq!(result["interrupted"], true);
    for key in ["verdict", "patch", "branch", "worktree", "receipt"] {
        assert!(result.get(key).is_none(), "fabricated claim: {key}");
    }
    assert!(!f.marker.exists());
    assert!(!f.ree.record_root.join(".ghost").exists());
}

#[tokio::test]
async fn ree_cancel_winner_retains_completed_evidence_without_promoting_job() {
    let f = Fixture::new(false);
    let fault = Arc::new(FaultStore::new(f.root.path()));
    fault.finalize_faults.store(1, Ordering::SeqCst);
    fault.cancel_on_fault.store(true, Ordering::SeqCst);
    let store: Arc<dyn JobStore + Send + Sync> = fault;
    let scheduler = f.scheduler(store.clone());
    let job = Job::new(JobType::InspectStatic, f.input());
    store.create(&job).await.unwrap();
    scheduler.start().await.unwrap();
    assert_eq!(
        terminal(&store, job.id, &f).await.status,
        JobStatus::Cancelled
    );
    scheduler.shutdown().await;
    let stored = store.get(job.id).await.unwrap();
    assert_eq!(stored.status, JobStatus::Cancelled);
    let result = stored
        .result
        .expect("late completion must retain evidence without overriding cancellation");
    assert_eq!(result["kind"], "static_inspection");
    assert_eq!(result["receipt"]["state"], "complete");
    assert_eq!(result["runtime_verified"], false);
    assert!(result.get("verdict").is_none());
    assert_eq!(
        result["receipt"],
        serde_json::to_value(
            ghost_ree::factory::verify_investigation(&f.ree.record_root, job.id).unwrap()
        )
        .unwrap()
    );
}
