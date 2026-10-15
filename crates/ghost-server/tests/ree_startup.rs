//! Exercise the real executable: invalid opt-in must fail before durable state.
use std::{
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "ghost-ree-startup-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }
    fn rejected(&self, trusted: bool, config: &str, expected_error: &str) {
        let config_file = self.0.join("ree.json");
        std::fs::write(&config_file, config).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_ghost-server"));
        command.current_dir(&self.0)
            .env("HOST", "127.0.0.1")
            .env("PORT", "0")
            .env("JOB_STORE_ROOT", self.0.join("jobs"))
            .env("WORKSPACE_ROOT", self.0.join("workspaces"))
            .env("GHOST_RUNS_DIR", self.0.join("runs"))
            .env("GHOST_REE_CONFIG", &config_file)
            .env_remove("GHOST_API_TOKEN")
            .env("GHOST_ALLOW_TRUSTED_LOCAL", if trusted { "1" } else { "0" })
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let mut child = command.spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if child.try_wait().unwrap().is_some() { break; }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("invalid opt-in did not reject startup");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(expected_error), "unexpected startup error: {stderr}");
        for name in ["jobs", "workspaces", "runs"] {
            assert!(!self.0.join(name).exists(), "invalid config created {name}");
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn unacknowledged_config_rejects_before_persistent_writes() {
    Fixture::new().rejected(false, "{}", "GHOST_ALLOW_TRUSTED_LOCAL");
}

#[test]
fn partial_config_rejects_before_persistent_writes() {
    Fixture::new().rejected(true, "{}", "GHOST_REE_CONFIG");
}

#[test]
fn malformed_config_rejects_before_persistent_writes() {
    Fixture::new().rejected(true, "not json", "GHOST_REE_CONFIG");
}
