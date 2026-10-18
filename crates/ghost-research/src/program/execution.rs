use super::{bundle, ProgramResult, MAX_BYTES, SNAPSHOT_BYTES};
use crate::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use crate::contracts::CandidateConfig;
use crate::evidence::ArtifactRef;
use crate::identity::artifact_digest;
use crate::pilot::wire::{Benchmark, Scores};
use crate::ports::ArtifactStore;

use ghost_process::{capture, CaptureReceipt, EvidenceSink, OutputLimits, Stream, Termination};
use std::fs::{File, OpenOptions};
use std::future::Future;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::sync::watch;
struct Sink {
    stdout: File,
    stderr: File,
    birth: PathBuf,
    nonce: String,
}
impl EvidenceSink for Sink {
    fn started(&mut self, process_id: Option<u32>) -> std::io::Result<()> {
        let bytes=serde_json::to_vec(&serde_json::json!({"schema_version":1,"process_id":process_id,"attempt_nonce":self.nonce,"observed_at_ms":super::now_ms().map_err(|e|std::io::Error::other(e.to_string()))?,"process_birth_time":"unmeasured","pid_reuse_safe_kill_authority":false})).map_err(std::io::Error::other)?;
        bundle::write_new(&self.birth, &bytes).map_err(|e| std::io::Error::other(e.to_string()))
    }
    fn write_chunk(&mut self, stream: Stream, bytes: &[u8]) -> std::io::Result<()> {
        let f = match stream {
            Stream::Stdout => &mut self.stdout,
            Stream::Stderr => &mut self.stderr,
        };
        f.write_all(bytes)?;
        f.flush()
    }
    fn finish(&mut self, _: &CaptureReceipt) -> std::io::Result<()> {
        self.stdout.sync_all()?;
        self.stderr.sync_all()
    }
}
pub struct Observation {
    pub scores: Option<Scores>,
    pub artifacts: Vec<ArtifactRef>,
    pub elapsed_ms: u64,
    pub unknown_effect: bool,
}
#[derive(Debug)]
struct ExecutionFailure {
    message: String,
    unknown_effect: bool,
}
impl std::fmt::Display for ExecutionFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for ExecutionFailure {}
pub struct Trial<'a> {
    pub root: &'a Path,
    pub study_id: &'a str,
    pub directory: &'a Path,
    pub bundle: &'a bundle::Bundle,
    pub config: &'a CandidateConfig,
    pub dataset: &'a str,
    pub deadline: Duration,
    pub nonce: &'a str,
}
impl Trial<'_> {
    pub async fn execute(&self) -> ProgramResult<Observation> {
        let started = Instant::now();
        bundle::validate_path(self.directory)?;
        std::fs::create_dir(self.directory)?;
        let result = self.work(started).await;
        let artifacts = FileArtifactStore::open(self.root.join("artifacts"), MAX_BYTES)?;
        let mut refs = Vec::new();
        for name in [
            "config.json",
            "ranker-input.json",
            "ranker-stdout.bin",
            "ranker-stderr.bin",
            "ranker-process.json",
            "ranker-birth.json",
            "evaluator-stdout.bin",
            "evaluator-stderr.bin",
            "evaluator-process.json",
            "evaluator-birth.json",
            "selections.json",
            "scores.json",
        ] {
            let path = self.directory.join(name);
            if path.exists() {
                refs.push(artifacts.put(&bundle::read(&path)?)?);
            }
        }
        let unknown_effect = result
            .as_ref()
            .err()
            .and_then(|e| e.downcast_ref::<ExecutionFailure>())
            .is_some_and(|e| e.unknown_effect);
        let (scores, error) = match result {
            Ok(score) => (Some(score), None),
            Err(error) => (None, Some(error.to_string())),
        };
        let diagnostic = serde_json::to_vec(
            &serde_json::json!({"error":error,"unknown_effect":unknown_effect,"elapsed_ms":started.elapsed().as_millis(),"child_activity":"unmeasured"}),
        )?;
        refs.push(artifacts.put(&diagnostic)?);
        Ok(Observation {
            scores,
            artifacts: refs,
            elapsed_ms: started.elapsed().as_millis().try_into()?,
            unknown_effect,
        })
    }
    async fn work(&self, started: Instant) -> ProgramResult<Scores> {
        let frozen = self.directory.join("bundle");
        let names = self.authorized_names()?;
        let artifacts = FileArtifactStore::open(self.root.join("artifacts"), MAX_BYTES)?;
        let captured = names
            .iter()
            .map(|name| {
                let reference = self
                    .bundle
                    .files
                    .get(*name)
                    .ok_or("incomplete phase bundle")?;
                Ok((*name, artifacts.read(reference)?))
            })
            .collect::<ProgramResult<Vec<_>>>()?;
        std::fs::create_dir(&frozen)?;
        for (name, bytes) in captured {
            bundle::write_new(&frozen.join(name), &bytes)?;
        }
        self.verify(&frozen)?;
        let raw = bundle::read(&frozen.join(self.dataset))?;
        let benchmark: Benchmark = crate::parse_strict(&raw, MAX_BYTES)?;
        benchmark.validate()?;
        let digest = artifact_digest(&raw);
        let input = serde_json::to_vec(&benchmark.ranker_input())?;
        let config = serde_json::to_vec(self.config)?;
        bundle::write_new(&self.directory.join("ranker-input.json"), &input)?;
        bundle::write_new(&self.directory.join("config.json"), &config)?;
        self.process(
            "ranker",
            &frozen.join("ranker.py"),
            &[
                ("--input", self.directory.join("ranker-input.json")),
                ("--config", self.directory.join("config.json")),
                ("--output", self.directory.join("selections.json")),
            ],
            self.remaining(started)?,
        )
        .await?;
        let selections = bundle::read(&self.directory.join("selections.json"))?;
        self.process(
            "evaluator",
            &frozen.join("evaluator.py"),
            &[
                ("--benchmark", frozen.join(self.dataset)),
                ("--selections", self.directory.join("selections.json")),
                ("--output", self.directory.join("scores.json")),
            ],
            self.remaining(started)?,
        )
        .await?;
        self.verify(&frozen)?;
        if bundle::read(&self.directory.join("config.json"))? != config
            || bundle::read(&self.directory.join("ranker-input.json"))? != input
            || bundle::read(&self.directory.join("selections.json"))? != selections
        {
            return Err("input/config/output changed during execution".into());
        }
        let scores = Scores::checked(
            &bundle::read(&self.directory.join("scores.json"))?,
            &benchmark,
            &digest,
        )?;
        if started.elapsed() > self.deadline {
            return Err("trial deadline elapsed before evidence admission".into());
        }
        Ok(scores)
    }
    fn remaining(&self, start: Instant) -> ProgramResult<Duration> {
        self.deadline
            .checked_sub(start.elapsed())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| "trial deadline exhausted".into())
    }
    fn verify(&self, frozen: &Path) -> ProgramResult<()> {
        let actual = artifact_digest(&bundle::read(&self.bundle.python)?);
        if actual != self.bundle.python_digest {
            return Err("qualified interpreter identity changed".into());
        }
        let names = self.authorized_names()?;
        let entries = std::fs::read_dir(frozen)?.collect::<std::io::Result<Vec<_>>>()?;
        if entries.len() != names.len()
            || entries
                .iter()
                .any(|e| !names.iter().any(|n| e.file_name() == *n))
        {
            return Err("phase workspace contains unauthorized members".into());
        }
        for name in names {
            let reference = self
                .bundle
                .files
                .get(name)
                .ok_or("incomplete phase bundle")?;
            if artifact_digest(&bundle::read(&frozen.join(name))?) != reference.digest {
                return Err("frozen execution bundle changed".into());
            }
        }
        Ok(())
    }
    fn authorized_names(&self) -> ProgramResult<[&str; 4]> {
        let datasets = ["benchmark.json", "exploration.json", "confirmation.json"];
        let scripts = ["ranker.py", "evaluator.py", "protocol.py"];
        if !datasets.contains(&self.dataset)
            || self.bundle.files.keys().any(|n| {
                !datasets.contains(&n.as_str())
                    && !scripts.contains(&n.as_str())
                    && n != "harness.json"
            })
        {
            return Err("unregistered phase dataset or bundle member".into());
        }
        Ok([scripts[0], scripts[1], scripts[2], self.dataset])
    }
    async fn process(
        &self,
        key: &str,
        script: &Path,
        args: &[(&str, PathBuf)],
        deadline: Duration,
    ) -> ProgramResult<()> {
        let setup_started = Instant::now();
        let mut command = Command::new(&self.bundle.python);
        // The controller owns cancellation and Job Object cleanup. Keep these
        // non-interactive workers off its console so neither Ctrl+C nor a
        // console-wide Ctrl+Break can race durable cancellation by killing them.
        #[cfg(windows)]
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW; captured pipes remain usable.
        command
            .arg("-I")
            .arg("-B")
            .arg(script)
            .current_dir(self.directory)
            .env_clear();
        for name in ["SystemRoot", "WINDIR", "TEMP", "TMP"] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        for (name, path) in args {
            command.arg(name).arg(path);
        }
        let open = |name: &str| {
            OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(self.directory.join(format!("{key}-{name}.bin")))
        };
        let mut sink = Sink {
            stdout: open("stdout")?,
            stderr: open("stderr")?,
            birth: self.directory.join(format!("{key}-birth.json")),
            nonce: self.nonce.to_owned(),
        };
        if std::env::var("GHOST_RESEARCH_TEST_PAUSE_BEFORE_SPAWN").as_deref() == Ok(key) {
            bundle::write_new(
                &self.directory.join(format!("{key}-admission-ready")),
                b"ready",
            )?;
            while !self
                .directory
                .join(format!("{key}-admission-release"))
                .is_file()
            {
                if setup_started.elapsed() >= deadline {
                    return Err("dispatch test barrier exceeded deadline".into());
                }
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
        }
        let store = FileStudyStore::open(self.root, SNAPSHOT_BYTES)?;
        let mut admission = Some(super::control::retry(
            || store.dispatch_guard(self.study_id),
            false,
        )?);
        let (send, cancel) = watch::channel(false);
        let deadline = deadline
            .checked_sub(setup_started.elapsed())
            .filter(|d| !d.is_zero())
            .ok_or("deadline expired during process setup")?;
        let future = capture(
            &mut command,
            deadline,
            OutputLimits {
                stdout_bytes: MAX_BYTES,
                stderr_bytes: MAX_BYTES,
            },
            cancel,
            &mut sink,
        );
        tokio::pin!(future);
        let guarded = std::future::poll_fn(|context| {
            let result = future.as_mut().poll(context);
            drop(admission.take());
            result
        });
        tokio::pin!(guarded);
        let receipt = loop {
            tokio::select! {
             receipt=&mut guarded=>break receipt,
             _=tokio::time::sleep(Duration::from_millis(25))=>{
              let cancelled=match store.cancellation_requested(self.study_id) {
               Ok(cancelled)=>cancelled,
               Err(crate::adapters::file_store::StoreError::Io(e)) if e.kind()==std::io::ErrorKind::WouldBlock=>false,
               Err(_)=>true,
              };
              if cancelled{let _=send.send(true);}
             }
            }
        };
        let stream = |s: &ghost_process::StreamCapture| serde_json::json!({"digest":artifact_digest(&s.prefix),"retained_bytes":s.prefix.len(),"observed_bytes":s.observed_bytes,"total_bytes":s.total_bytes,"complete":s.complete});
        let value = serde_json::json!({"schema_version":1,"process_id":receipt.process_id,"command":self.bundle.python,"executable_digest":self.bundle.python_digest,"script":script,"args":args,"termination":format!("{:?}",receipt.termination),"exit_code":receipt.status.and_then(|s|s.code()),"stdout":stream(&receipt.stdout),"stderr":stream(&receipt.stderr),"error":receipt.error.as_ref().map(ToString::to_string),"sink_error":receipt.sink_error.as_ref().map(ToString::to_string),"cleanup_error":receipt.cleanup_error.as_ref().map(ToString::to_string)});
        bundle::write_new(
            &self.directory.join(format!("{key}-process.json")),
            &serde_json::to_vec(&value)?,
        )
        .map_err(|error| {
            Box::new(ExecutionFailure {
                message: error.to_string(),
                unknown_effect: receipt.cleanup_error.is_some(),
            }) as Box<dyn std::error::Error + Send + Sync>
        })?;
        if receipt.termination != Termination::Exited
            || !receipt.status.is_some_and(|s| s.success())
            || !receipt.stdout.complete
            || !receipt.stderr.complete
            || receipt.error.is_some()
            || receipt.sink_error.is_some()
            || receipt.cleanup_error.is_some()
        {
            return Err(Box::new(ExecutionFailure {
                message: format!("{key} failed; raw evidence retained"),
                unknown_effect: receipt.cleanup_error.is_some(),
            }));
        }
        Ok(())
    }
}
