use ghost_core::ids::{JobId, TaskId};
use ghost_core::worker::{NodeBudgets, PermissionSet, RuntimeId, WorkerRequest};
use ghost_runtime::worker::{CustomRuntime, WorkerRuntime};
use std::collections::HashMap;
use std::time::Duration;

fn fixture(script: &str, prompt: String) -> (tempfile::TempDir, CustomRuntime, WorkerRequest) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("worker.py");
    std::fs::write(&path, script).unwrap();
    let program = if cfg!(windows) { "python" } else { "python3" };
    let runtime = CustomRuntime::new(HashMap::from([(
        "fixture".into(),
        (program.into(), vec![path.to_string_lossy().into_owned()]),
    )]));
    let request = WorkerRequest {
        task_id: TaskId::new(),
        job_id: JobId::new(),
        runtime: RuntimeId::Custom("fixture".into()),
        workspace: dir.path().to_path_buf(),
        prompt,
        model: None,
        permissions: PermissionSet::default(),
        budgets: NodeBudgets::default(),
        env: HashMap::new(),
    };
    (dir, runtime, request)
}

#[tokio::test]
async fn large_stdin_and_early_output_do_not_deadlock() {
    let script = "import json,sys\nprint(json.dumps({'type':'message','text':'x'*131072}),flush=True)\nsys.stderr.write('y'*131072+'\\n');sys.stderr.flush()\nr=json.load(sys.stdin)\nprint(json.dumps({'type':'final','message':str(len(r['prompt']))}),flush=True)\n";
    let (_dir, runtime, request) = fixture(script, "p".repeat(1024 * 1024));
    let expected = request.prompt.len().to_string();
    let (future, _handle) = runtime.spawn(request);
    let result = tokio::time::timeout(Duration::from_secs(20), future)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.final_message.as_deref(), Some(expected.as_str()));
}

#[tokio::test]
async fn dropped_worker_future_stops_owned_descendant() {
    let script = "import json,subprocess,sys,time\nfrom pathlib import Path\njson.load(sys.stdin)\nsubprocess.Popen([sys.executable,'-c',\"import time;from pathlib import Path;time.sleep(2);Path('late').write_text('orphan')\"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)\nPath('ready').write_text('ready')\ntime.sleep(30)\n";
    let (dir, runtime, request) = fixture(script, "bounded cleanup".into());
    let (future, _handle) = runtime.spawn(request);
    let task = tokio::spawn(future);
    tokio::time::timeout(Duration::from_secs(15), async {
        while !dir.path().join("ready").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    task.abort();
    let _ = task.await;
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert!(
        !dir.path().join("late").exists(),
        "cancelled worker left an owned descendant executing"
    );
}

#[tokio::test]
async fn api_bearer_credential_is_not_forwarded_to_worker() {
    let script = "import json,os,sys\njson.load(sys.stdin)\nprint(json.dumps({'type':'final','message':'present' if 'GHOST_API_TOKEN' in os.environ else 'absent'}),flush=True)\n";
    let (_dir, runtime, mut request) = fixture(script, "credential boundary".into());
    request.env.insert(
        "GHOST_API_TOKEN".into(),
        "fixture-only-not-forwarded".into(),
    );
    let (future, _handle) = runtime.spawn(request);
    let result = tokio::time::timeout(Duration::from_secs(15), future)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.final_message.as_deref(), Some("absent"));
}
