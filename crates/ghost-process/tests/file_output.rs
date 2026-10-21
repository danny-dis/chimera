use ghost_process::{output_to_files, OutputLimits};
use std::{fs, time::Duration};
use tokio::process::Command;

struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("ghost-stream-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> &std::path::Path { &self.0 }
}
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

fn command(script: &str) -> Command {
    let mut c = Command::new(if cfg!(windows) { "python" } else { "python3" });
    c.args(["-c", script]);
    c
}

#[tokio::test]
async fn captures_more_than_memory_default_without_truncation() {
    let root = Temp::new();
    let out = root.path().join("out");
    let err = root.path().join("err");
    let r = output_to_files(&mut command("import sys; sys.stdout.buffer.write(b'x' * (9*1024*1024)); sys.stderr.buffer.write(b'warn')"), Duration::from_secs(30), OutputLimits { stdout_bytes: 10*1024*1024, stderr_bytes: 4 }, &out, &err).await.unwrap();
    assert!(r.status.success());
    assert_eq!(r.stdout_bytes, 9*1024*1024);
    assert_eq!(r.stderr_bytes, 4);
    assert_eq!(fs::metadata(out).unwrap().len(), r.stdout_bytes);
    assert_eq!(fs::read(err).unwrap(), b"warn");
}

#[tokio::test]
async fn overflow_is_failure_with_only_unpublished_partial() {
    let root = Temp::new();
    let out = root.path().join("out");
    let err = root.path().join("err");
    let e = output_to_files(&mut command("print('too much')"), Duration::from_secs(30), OutputLimits { stdout_bytes: 1, stderr_bytes: 10 }, &out, &err).await.unwrap_err();
    assert!(e.to_string().contains("stdout"));
    assert!(!out.exists());
    assert!(!err.exists());
}

#[tokio::test]
async fn existing_destinations_never_overwritten_or_spawned() {
    let root = Temp::new();
    let out = root.path().join("out");
    let err = root.path().join("err");
    fs::write(&out, b"keep").unwrap();
    let e = output_to_files(&mut command("print('replace')"), Duration::from_secs(30), OutputLimits::default(), &out, &err).await.unwrap_err();
    assert_eq!(e.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(out).unwrap(), b"keep");
    assert!(!err.exists());
}

#[tokio::test]
async fn nonzero_exit_retains_exact_streams_but_status_is_not_success() {
    let root = Temp::new();
    let out = root.path().join("out");
    let err = root.path().join("err");
    let r = output_to_files(&mut command("import sys; sys.stdout.buffer.write(b'\\x00\\xff'); sys.stderr.write('failed'); sys.exit(7)"), Duration::from_secs(30), OutputLimits::default(), &out, &err).await.unwrap();
    assert_eq!(r.status.code(), Some(7));
    assert_eq!(fs::read(out).unwrap(), [0,255]);
    assert_eq!(fs::read(err).unwrap(), b"failed");
}

#[tokio::test]
async fn deadline_never_publishes_successful_output() {
    let root = Temp::new();
    let out = root.path().join("out");
    let err = root.path().join("err");
    let e = output_to_files(&mut command("import time; time.sleep(5)"), Duration::from_millis(100), OutputLimits::default(), &out, &err).await.unwrap_err();
    assert_eq!(e.kind(), std::io::ErrorKind::TimedOut);
    assert!(!out.exists());
    assert!(!err.exists());
}

#[tokio::test]
async fn cross_stream_partial_alias_is_rejected_before_capture() {
    let root=Temp::new();let out=root.path().join("X");let err=root.path().join("X.partial");
    let error=output_to_files(&mut command("print('must not spawn')"),Duration::from_secs(30),OutputLimits::default(),&out,&err).await.unwrap_err();
    assert_eq!(error.kind(),std::io::ErrorKind::InvalidInput);
    assert!(!out.exists());assert!(!err.exists());assert!(!root.path().join("X.partial.partial").exists());
}
