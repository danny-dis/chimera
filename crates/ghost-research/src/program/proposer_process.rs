//! Registered, bounded proposal adapter. Supervision is not a model-server sandbox.
use super::{bundle, control, ProgramResult, MAX_BYTES, SNAPSHOT_BYTES};
use crate::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use crate::contracts::Digest;
use crate::evidence::ArtifactRef;
use crate::identity::artifact_digest;
use crate::ports::ArtifactStore;
use ghost_process::{capture, CaptureReceipt, EvidenceSink, OutputLimits, Stream, Termination};
use std::fs::{File, OpenOptions};
use std::future::Future;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::{process::Command, sync::watch};
pub(super) const ADAPTER: &[u8] = include_bytes!("../../../../research/proposer/local_model.py");
struct Sink {
    stdout: File,
    stderr: File,
    birth: PathBuf,
}
impl EvidenceSink for Sink {
    fn started(&mut self, process_id: Option<u32>) -> std::io::Result<()> {
        let raw = serde_json::to_vec(
            &serde_json::json!({"process_id":process_id,"pid_reuse_safe_kill_authority":false}),
        )
        .map_err(std::io::Error::other)?;
        bundle::write_new(&self.birth, &raw).map_err(|e| std::io::Error::other(e.to_string()))
    }
    fn write_chunk(&mut self, stream: Stream, bytes: &[u8]) -> std::io::Result<()> {
        let file = match stream {
            Stream::Stdout => &mut self.stdout,
            Stream::Stderr => &mut self.stderr,
        };
        file.write_all(bytes)?;
        file.flush()
    }
    fn finish(&mut self, _: &CaptureReceipt) -> std::io::Result<()> {
        self.stdout.sync_all()?;
        self.stderr.sync_all()
    }
}
pub(super) struct Observation {
    pub raw: Option<Vec<u8>>,
    pub artifacts: Vec<ArtifactRef>,
    pub elapsed_ms: u64,
    pub unknown_effect: bool,
}
pub(super) struct Call<'a> {
    pub root: &'a Path,
    pub study_id: &'a str,
    pub directory: &'a Path,
    pub python: &'a Path,
    pub python_digest: &'a Digest,
    pub request: &'a [u8],
    pub deadline: Duration,
}
impl Call<'_> {
    pub async fn execute(&self) -> ProgramResult<Observation> {
        let started = Instant::now();
        if self.request.len() > 262_144
            || artifact_digest(&bundle::read(self.python)?) != *self.python_digest
        {
            return Err("proposal request bound or interpreter identity changed".into());
        }
        bundle::validate_path(self.directory)?;
        std::fs::create_dir_all(
            self.directory
                .parent()
                .ok_or("proposal directory parent missing")?,
        )?;
        std::fs::create_dir(self.directory)?;
        bundle::write_new(&self.directory.join("request.json"), self.request)?;
        bundle::write_new(&self.directory.join("adapter.py"), ADAPTER)?;
        let open = |name: &str| {
            OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(self.directory.join(name))
        };
        let mut sink = Sink {
            stdout: open("stdout.bin")?,
            stderr: open("stderr.bin")?,
            birth: self.directory.join("birth.json"),
        };
        let mut command = Command::new(self.python);
        #[cfg(windows)]
        command.creation_flags(0x0800_0000);
        command
            .arg("-I")
            .arg("-B")
            .arg(self.directory.join("adapter.py"))
            .arg("--request")
            .arg(self.directory.join("request.json"))
            .current_dir(self.directory)
            .env_clear();
        for name in ["SystemRoot", "WINDIR", "TEMP", "TMP"] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        let store = FileStudyStore::open(self.root, SNAPSHOT_BYTES)?;
        let mut guard = Some(control::retry(
            || store.dispatch_guard(self.study_id),
            false,
        )?);
        let deadline = self
            .deadline
            .checked_sub(started.elapsed())
            .filter(|v| !v.is_zero())
            .ok_or("proposal setup exceeded deadline")?;
        let (send, cancel) = watch::channel(false);
        let future = capture(
            &mut command,
            deadline,
            OutputLimits {
                stdout_bytes: 65_536,
                stderr_bytes: 65_536,
            },
            cancel,
            &mut sink,
        );
        tokio::pin!(future);
        let guarded = std::future::poll_fn(|cx| {
            let result = future.as_mut().poll(cx);
            drop(guard.take());
            result
        });
        tokio::pin!(guarded);
        let receipt = loop {
            tokio::select! {
                receipt = &mut guarded => break receipt,
                _ = tokio::time::sleep(Duration::from_millis(25)) => {
                    let requested = match store.cancellation_requested(self.study_id) {
                        Ok(value) => value,
                        Err(crate::adapters::file_store::StoreError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => false,
                        Err(_) => true,
                    };
                    if requested { let _ = send.send(true); }
                }
            }
        };
        let mut evidence_errors = Vec::new();
        let mut integrity = true;
        for (name, path, expected) in [
            (
                "request.json",
                self.directory.join("request.json"),
                artifact_digest(self.request),
            ),
            (
                "adapter.py",
                self.directory.join("adapter.py"),
                artifact_digest(ADAPTER),
            ),
            (
                "interpreter",
                self.python.to_path_buf(),
                self.python_digest.clone(),
            ),
        ] {
            match bundle::read(&path) {
                Ok(raw) if artifact_digest(&raw) == expected => (),
                Ok(_) => {
                    integrity = false;
                    evidence_errors.push(serde_json::json!({"name":name,"stage":"integrity","error":"content_identity_changed"}));
                }
                Err(error) => {
                    integrity = false;
                    evidence_errors.push(serde_json::json!({"name":name,"stage":"integrity","error":error.to_string().chars().take(512).collect::<String>()}));
                }
            }
        }
        let artifacts = match FileArtifactStore::open(self.root.join("artifacts"), MAX_BYTES) {
            Ok(store) => Some(store),
            Err(error) => {
                evidence_errors.push(serde_json::json!({"name":"artifact_store","stage":"artifact_open","error":error.to_string().chars().take(512).collect::<String>()}));
                None
            }
        };
        let mut refs = Vec::new();
        // Capture buffers are independent of later file readability/mutation.
        for (name, raw) in [
            ("stdout_capture", &receipt.stdout.prefix),
            ("stderr_capture", &receipt.stderr.prefix),
        ] {
            if let Some(store) = &artifacts {
                match store.put(raw) {
                    Ok(reference) => refs.push(reference),
                    Err(error) => evidence_errors.push(serde_json::json!({"name":name,"stage":"artifact_put","error":error.to_string().chars().take(512).collect::<String>()})),
                }
            }
        }
        for name in [
            "request.json",
            "adapter.py",
            "stdout.bin",
            "stderr.bin",
            "birth.json",
        ] {
            match bundle::read(&self.directory.join(name)) {
                Ok(raw) => if let Some(store) = &artifacts {
                    match store.put(&raw) {
                        Ok(reference) => refs.push(reference),
                        Err(error) => evidence_errors.push(serde_json::json!({"name":name,"stage":"artifact_put","error":error.to_string().chars().take(512).collect::<String>()})),
                    }
                },
                Err(error) => evidence_errors.push(serde_json::json!({"name":name,"stage":"artifact_read","error":error.to_string().chars().take(512).collect::<String>()})),
            }
        }
        let mut successful = receipt.termination == Termination::Exited
            && receipt.status.is_some_and(|s| s.success())
            && receipt.stdout.complete
            && receipt.stderr.complete
            && receipt.error.is_none()
            && receipt.sink_error.is_none()
            && receipt.cleanup_error.is_none()
            && integrity
            && evidence_errors.is_empty();
        // Stopping the adapter does not prove an inference server stopped its work.
        let mut process = serde_json::json!({"termination":format!("{:?}",receipt.termination),"exit_code":receipt.status.and_then(|s| s.code()),"process_id":receipt.process_id,"stdout_complete":receipt.stdout.complete,"stderr_complete":receipt.stderr.complete,"error":receipt.error.as_ref().map(ToString::to_string),"cleanup_error":receipt.cleanup_error.as_ref().map(ToString::to_string),"sink_error":receipt.sink_error.as_ref().map(ToString::to_string),"integrity":integrity,"evidence_errors":evidence_errors,"unknown_effect":!successful,"model_server_work_completion":"unmeasured","adapter_digest":artifact_digest(ADAPTER),"python_digest":self.python_digest});
        let mut bytes = serde_json::to_vec(&process)?;
        // Independent sinks: failure of the run-file must not prevent using
        // writable artifact/snapshot storage. Never overwrite a colliding entry.
        if let Err(error) = bundle::write_new(&self.directory.join("process.json"), &bytes) {
            successful = false;
            process["unknown_effect"] = true.into();
            process["evidence_errors"].as_array_mut().expect("receipt errors array").push(serde_json::json!({"name":"process.json","stage":"receipt_publication","error":error.to_string().chars().take(512).collect::<String>()}));
            bytes = serde_json::to_vec(&process)?;
        }
        if let Some(store) = &artifacts {
            match store.put(&bytes) {
                Ok(reference) => refs.push(reference),
                Err(error) => {
                    successful = false;
                    process["unknown_effect"] = true.into();
                    process["evidence_errors"].as_array_mut().expect("receipt errors array").push(serde_json::json!({"name":"process.json","stage":"receipt_artifact_publication","error":error.to_string().chars().take(512).collect::<String>()}));
                    let diagnostic = serde_json::to_vec(&process)?;
                    let _ = bundle::write_new(
                        &self.directory.join("process-publication-error.json"),
                        &diagnostic,
                    );
                    if let Ok(reference) = store.put(&diagnostic) {
                        refs.push(reference);
                    }
                }
            }
        }
        Ok(Observation {
            raw: successful.then(|| receipt.stdout.prefix.clone()),
            artifacts: refs,
            elapsed_ms: started.elapsed().as_millis().try_into()?,
            unknown_effect: !successful,
        })
    }
}
