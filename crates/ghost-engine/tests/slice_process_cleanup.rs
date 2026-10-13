use ghost_engine::slice::shell;
use std::time::Duration;

fn probe(dir: &std::path::Path) -> String {
    std::fs::write(
        dir.join("probe.py"),
        "import pathlib,time\npathlib.Path('ready').write_text('ready')\ntime.sleep(2)\npathlib.Path('late').write_text('orphan')\n",
    ).unwrap();
    let python = if cfg!(windows) { "python" } else { "python3" };
    format!("{python} probe.py")
}

async fn ready(dir: &std::path::Path) {
    tokio::time::timeout(Duration::from_secs(10), async {
        while !dir.join("ready").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("owned subprocess never started");
}

#[tokio::test]
async fn dropping_shell_future_stops_owned_subprocess() {
    let dir = tempfile::tempdir().unwrap();
    let command = probe(dir.path());
    let cwd = dir.path().to_path_buf();
    let task = tokio::spawn(async move { shell::shell(&cwd, &command).await });
    ready(dir.path()).await;
    task.abort();
    let _ = task.await;
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert!(
        !dir.path().join("late").exists(),
        "dropped shell left an owned child alive"
    );
}

#[tokio::test]
async fn external_shell_deadline_stops_owned_subprocess() {
    let dir = tempfile::tempdir().unwrap();
    let command = probe(dir.path());
    let cwd = dir.path().to_path_buf();
    let task = tokio::spawn(async move {
        let execution = shell::shell(&cwd, &command);
        tokio::pin!(execution);
        tokio::select! {
            result = &mut execution => Ok(result),
            _ = ready(&cwd) => tokio::time::timeout(Duration::from_millis(100), execution).await,
        }
    });
    let result = task.await.unwrap();
    assert!(
        result.is_err(),
        "expected a deadline after startup, got {result:?}"
    );
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert!(
        !dir.path().join("late").exists(),
        "shell timeout left an owned child alive"
    );
}
