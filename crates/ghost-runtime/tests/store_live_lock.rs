//! A live kernel lock is never crash debris merely because its file is old.
use ghost_core::job::{Job, JobType};
use ghost_core::ports::JobStore;
use ghost_runtime::FileJobStore;
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

#[test]
fn old_live_kernel_lock_cannot_be_stolen() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileJobStore::new(dir.path());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    runtime.block_on(store.create(&job)).unwrap();
    let path = dir.path().join(format!(".{}.lock", job.id));
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .unwrap();
    lock.lock().unwrap();
    lock.set_times(std::fs::FileTimes::new().set_modified(SystemTime::UNIX_EPOCH))
        .unwrap();
    let mut next = job.clone();
    next.mark_running();
    let (send, receive) = mpsc::channel();
    let contender = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        send.send(rt.block_on(store.update(&next))).unwrap();
    });
    let early = receive.recv_timeout(Duration::from_millis(500));
    drop(lock);
    assert!(
        matches!(early, Err(mpsc::RecvTimeoutError::Timeout)),
        "live old lock was bypassed: {early:?}"
    );
    assert!(receive
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .is_ok());
    contender.join().unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn contention_yields_and_delete_respects_live_lock() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileJobStore::new(dir.path());
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    store.create(&job).await.unwrap();
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.path().join(format!(".{}.lock", job.id)))
        .unwrap();
    lock.lock().unwrap();
    let id = job.id;
    let deleting = tokio::spawn(async move { store.delete(id).await });
    tokio::time::timeout(
        Duration::from_secs(2),
        tokio::time::sleep(Duration::from_millis(100)),
    )
    .await
    .expect("lock contention blocked the current-thread executor");
    assert!(!deleting.is_finished(), "delete bypassed the writer lock");
    assert!(dir.path().join(format!("{id}.json")).is_file());
    drop(lock);
    tokio::time::timeout(Duration::from_secs(2), deleting)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(!dir.path().join(format!("{id}.json")).exists());
}

#[test]
fn lock_helper_child() {
    let Some(path) = std::env::var_os("GHOST_LOCK_TEST_PATH") else {
        return;
    };
    let ready = std::env::var_os("GHOST_LOCK_TEST_READY").unwrap();
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    file.lock().unwrap();
    std::fs::write(ready, b"locked").unwrap();
    std::thread::sleep(Duration::from_secs(60));
    drop(file);
}

#[test]
fn crashed_process_releases_lock_without_waiting_for_file_age() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileJobStore::new(dir.path());
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let job = Job::new(JobType::Analyze, serde_json::json!({}));
    rt.block_on(store.create(&job)).unwrap();
    let lock_path = dir.path().join(format!(".{}.lock", job.id));
    let ready = dir.path().join("child-ready");
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "lock_helper_child", "--nocapture"])
        .env("GHOST_LOCK_TEST_PATH", &lock_path)
        .env("GHOST_LOCK_TEST_READY", &ready)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let started = std::time::Instant::now();
    while !ready.exists() && started.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(10));
    }
    let acquired = ready.exists();
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(acquired, "child did not acquire the OS lock");
    let mut running = job.clone();
    running.mark_running();
    let start = std::time::Instant::now();
    rt.block_on(store.update(&running)).unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "crash recovery waited for a lease age"
    );
    assert!(lock_path.is_file(), "coordination inode was unlinked");
}
