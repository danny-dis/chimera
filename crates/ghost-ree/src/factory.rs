//! Factory-owned investigation records. Reuses RunLog; no scheduler or second database.
use crate::scope::{atomic_write, inventory, validate_config};
use crate::{inspect, Config, Request};
use anyhow::{ensure, Context, Result};
use ghost_core::ids::JobId;
use ghost_core::runlog::{InvestigationArtifact, InvestigationState, RunEvent, RunLog};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::future::Future;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub type Cancellation = Pin<Box<dyn Future<Output = ()> + Send>>;

pub struct FactoryRequest {
    pub repo: PathBuf,
    pub allowed_root: PathBuf,
    pub target: PathBuf,
    pub trusted_local: bool,
}

#[derive(Debug, Serialize)]
pub struct FactoryReceipt {
    pub investigation_id: JobId,
    pub state: InvestigationState,
    pub run_log: PathBuf,
    pub evidence_dir: PathBuf,
    pub evidence_id: Option<String>,
    pub artifacts: Vec<InvestigationArtifact>,
    pub runtime_verified: bool,
    pub report: Option<Value>,
    pub error: Option<String>,
}

const FILES: &[&str] = &[
    "manifest.json",
    "report.json",
    "node-version.stdout",
    "node-version.stderr",
    "node-version.json",
    "rea-version.stdout",
    "rea-version.stderr",
    "rea-version.json",
    "readiness.stdout",
    "readiness.stderr",
    "readiness.json",
    "analysis.stdout",
    "analysis.stderr",
    "analysis.json",
];

fn plain(path: &Path, directory: bool) -> Result<()> {
    let m = std::fs::symlink_metadata(path)?;
    ensure!(!m.file_type().is_symlink(), "record links unsupported");
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            m.file_attributes() & 0x400 == 0,
            "record reparse points unsupported"
        );
    }
    ensure!(
        if directory { m.is_dir() } else { m.is_file() },
        "invalid record entry type"
    );
    Ok(())
}

/// Check prospective Factory record placement without creating directories or logs.
/// Existing ancestry is resolved exactly as it is during record creation.
pub fn validate_record_placement(repo: &Path, target: &Path) -> Result<()> {
    let target = std::fs::canonicalize(target)?;
    record_directories(repo, true, Some(&target))?;
    Ok(())
}

fn record_directories(
    repo: &Path,
    allow_missing: bool,
    target: Option<&Path>,
) -> Result<Vec<PathBuf>> {
    let repo = std::fs::canonicalize(repo).context("Factory record root unavailable")?;
    ensure!(repo.is_dir(), "Factory record root must be a directory");
    let mut path = repo;
    let mut directories = Vec::new();
    // Resolve every existing component before creating anything: on Windows,
    // joining `.ghost` does not preserve an existing `.GHOST` directory's case.
    for name in [".ghost", "runs"] {
        path.push(name);
        match std::fs::symlink_metadata(&path) {
            Ok(_) => {
                plain(&path, true)?;
                path = std::fs::canonicalize(&path)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && allow_missing => {}
            Err(e) => return Err(e.into()),
        }
        directories.push(path.clone());
    }
    if let Some(target) = target {
        ensure!(
            !path.starts_with(target),
            "Factory records cannot be inside target"
        );
    }
    Ok(directories)
}

fn records(repo: &Path, create: bool, target: Option<&Path>) -> Result<PathBuf> {
    let directories = record_directories(repo, create, target)?;
    let path = directories.last().context("Factory record path missing")?;
    for directory in &directories {
        if create && !directory.try_exists()? {
            std::fs::create_dir(directory)?;
        }
        plain(directory, true)?;
    }
    Ok(std::fs::canonicalize(path)?)
}

fn artifact(dir: &Path, name: &str) -> Result<InvestigationArtifact> {
    ensure!(FILES.contains(&name), "unsupported artifact name");
    let path = dir.join(name);
    plain(&path, false)?;
    let mut reader = std::fs::File::open(path)?.take(64 * 1024 * 1024 + 1);
    let mut hash = Sha256::new();
    let mut bytes = 0;
    let mut chunk = [0; 65536];
    loop {
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        ensure!(bytes <= 64 * 1024 * 1024, "artifact quota exceeded");
        hash.update(&chunk[..n]);
    }
    Ok(InvestigationArtifact {
        name: name.into(),
        bytes,
        sha256: format!("{:x}", hash.finalize()),
    })
}

fn manifest(dir: &Path) -> Result<Value> {
    plain(&dir.join("manifest.json"), false)?;
    ensure!(
        std::fs::metadata(dir.join("manifest.json"))?.len() <= 2 * 1024 * 1024,
        "manifest quota exceeded"
    );
    Ok(serde_json::from_slice(&std::fs::read(
        dir.join("manifest.json"),
    )?)?)
}

/// Read back retained bytes after restart; never reruns, repairs or promotes the provider.
pub fn verify_investigation(repo: &Path, id: JobId) -> Result<FactoryReceipt> {
    let runs = records(repo, false, None)?;
    let log = RunLog::new(&runs, &id)?;
    plain(log.path(), false)?;
    ensure!(
        std::fs::metadata(log.path())?.len() <= 256 * 1024,
        "investigation log quota exceeded"
    );
    let events = log.replay()?;
    ensure!(
        events.len() == 3,
        "investigation incomplete or unexpected event sequence"
    );
    ensure!(
        matches!(&events[0], RunEvent::RunCreated { job_id, .. } if *job_id == id),
        "investigation identity mismatch"
    );
    let dir = runs.join(format!("{id}.ree"));
    plain(&dir, true)?;
    ensure!(
        matches!(&events[1], RunEvent::InvestigationStarted { evidence_dir, .. } if Path::new(evidence_dir) == dir),
        "investigation artifact directory mismatch"
    );
    let RunEvent::InvestigationFinished {
        state,
        evidence_id,
        artifacts,
        error,
    } = &events[2]
    else {
        anyhow::bail!("investigation has no terminal receipt");
    };
    let mut names = std::collections::HashSet::new();
    for expected in artifacts {
        ensure!(names.insert(&expected.name), "duplicate artifact reference");
        ensure!(
            artifact(&dir, &expected.name)? == *expected,
            "artifact hash/size mismatch: {}",
            expected.name
        );
    }
    ensure!(
        names.contains(&"manifest.json".to_string()),
        "manifest reference missing"
    );
    let m = manifest(&dir)?;
    ensure!(
        m["schema"] == "ghost-ree-investigation-v1",
        "unexpected manifest schema"
    );
    let mut report = None;
    if *state == InvestigationState::PublicationFailed {
        // Only this explicit non-success state can retain the initial manifest.
        // The logged underlying error explains why no terminal manifest exists.
        ensure!(
            m["state"] == "started",
            "publication failure must retain an incomplete manifest"
        );
        ensure!(
            evidence_id.is_none(),
            "publication failure cannot claim completed evidence"
        );
        ensure!(
            error
                .as_deref()
                .and_then(|e| e.strip_prefix("provider terminal manifest publication incomplete: "))
                .is_some_and(|e| !e.trim().is_empty()),
            "publication failure missing underlying publication error"
        );
    } else {
        ensure!(
            m["state"] == serde_json::to_value(state)?,
            "manifest/terminal state mismatch"
        );
    }
    if *state == InvestigationState::Complete {
        ensure!(
            names.contains(&"analysis.stdout".to_string())
                && names.contains(&"report.json".to_string()),
            "complete investigation missing canonical evidence/report"
        );
        ensure!(
            evidence_id.is_some() && m["evidence_id"] == json!(evidence_id),
            "evidence identity mismatch"
        );
        let raw = artifacts
            .iter()
            .find(|a| a.name == "analysis.stdout")
            .unwrap();
        ensure!(m["raw_sha256"] == raw.sha256, "canonical hash mismatch");
        let report_path = dir.join("report.json");
        ensure!(
            std::fs::metadata(&report_path)?.len() <= 256 * 1024,
            "report quota exceeded"
        );
        let view: Value = serde_json::from_slice(&std::fs::read(report_path)?)?;
        ensure!(
            view["evidence_id"] == json!(evidence_id)
                && view["raw_sha256"] == raw.sha256
                && view["runtime_verified"] == false,
            "report identity/runtime claim mismatch"
        );
        report = Some(view);
    }
    Ok(FactoryReceipt {
        investigation_id: id,
        state: *state,
        run_log: log.path().into(),
        evidence_dir: dir,
        evidence_id: evidence_id.clone(),
        artifacts: artifacts.clone(),
        runtime_verified: false,
        report,
        error: error.clone(),
    })
}

/// Synchronous operator operation, not a server job. Dropping provider futures requests guarded cleanup.
pub async fn inspect_in_factory(
    config: &Config,
    request: &FactoryRequest,
    cancel: Cancellation,
) -> Result<FactoryReceipt> {
    inspect_in_factory_with_id(config, request, cancel, JobId::new()).await
}

/// Scheduler-owned identity; create-new logs prevent duplicate effects/overwriting.
pub async fn inspect_in_factory_with_id(
    config: &Config,
    request: &FactoryRequest,
    mut cancel: Cancellation,
    id: JobId,
) -> Result<FactoryReceipt> {
    validate_config(config)?;
    ensure!(
        request.trusted_local,
        "explicit trusted-local authorization required"
    );
    let root = std::fs::canonicalize(&request.allowed_root)?;
    let target = std::fs::canonicalize(&request.target)?;
    ensure!(
        root.is_dir() && target.is_dir() && target.starts_with(&root),
        "target must be beneath allowed root"
    );
    inventory(&target, config)?;
    let repo = std::fs::canonicalize(&request.repo)?;
    let runs = records(&repo, true, Some(&target))?;
    let output = runs.join(format!("{id}.ree"));
    let log = RunLog::create_new(&runs, &id)?;
    log.append(&RunEvent::RunCreated {
        job_id: id,
        spec_summary: "Trusted-local static JavaScript inspection (not reconstruction)".into(),
    })?;
    log.append(&RunEvent::InvestigationStarted {
        target: target.to_string_lossy().into(),
        evidence_dir: output.to_string_lossy().into(),
    })?;
    let req = Request {
        allowed_root: root,
        target: target.clone(),
        output: output.clone(),
        trusted_local: true,
    };
    let mut cancelled = false;
    let result = tokio::select! {
        biased;
        _ = &mut cancel => { cancelled = true; Err(anyhow::anyhow!("investigation cancelled by controller")) },
        result = inspect(config, &req) => result,
    };
    let mut state = if cancelled {
        InvestigationState::Cancelled
    } else if result.is_ok() {
        InvestigationState::Complete
    } else {
        InvestigationState::Failed
    };
    let mut error = result.as_ref().err().map(|e| format!("{e:#}"));
    if !cancelled
        && result.is_err()
        && output.join("manifest.json").try_exists()?
        && manifest(&output)?["state"] == "started"
    {
        // inspect publishes a terminal manifest before returning an ordinary
        // provider failure. An error with only `started` retained means that
        // publication itself failed; do not rewrite or promote those bytes.
        state = InvestigationState::PublicationFailed;
        error = Some(format!(
            "provider terminal manifest publication incomplete: {}",
            error
                .as_deref()
                .context("publication failure missing provider error")?
        ));
    }
    if cancelled || !output.join("manifest.json").exists() {
        // Fallback publication must use the same checked ancestry as the
        // provider path, even when inspect rejected its output directory.
        ensure!(
            records(&repo, false, Some(&target))? == runs,
            "Factory record root changed"
        );
        if !output.exists() {
            std::fs::create_dir(&output)?;
        }
        plain(&output, true)?;
        ensure!(
            !std::fs::canonicalize(&output)?.starts_with(&target),
            "Factory records cannot be inside target"
        );
        let mut m = if output.join("manifest.json").exists() {
            manifest(&output)?
        } else {
            json!({"schema":"ghost-ree-investigation-v1", "target":target, "config":config,
                "cleanup":"guarded-not-independently-verified", "trust_mode":"trusted-local-not-sandboxed"})
        };
        m["state"] = json!(state);
        m["error"] = json!(error);
        atomic_write(&output, "manifest.json", &serde_json::to_vec_pretty(&m)?)?;
    }
    let mut artifacts = Vec::new();
    for name in FILES {
        if output.join(name).try_exists()? {
            artifacts.push(artifact(&output, name)?);
        }
    }
    let evidence_id = result.as_ref().ok().map(|r| r.evidence_id.clone());
    log.append(&RunEvent::InvestigationFinished {
        state,
        evidence_id,
        artifacts,
        error,
    })?;
    let receipt = verify_investigation(&repo, id)
        .with_context(|| format!("read-back failed; run log: {}", log.path().display()))?;
    if let Err(e) = result {
        anyhow::bail!(
            "{e:#}; investigation_id={id}; run log: {}",
            log.path().display()
        );
    }
    Ok(receipt)
}
