//! Finite, explicitly authorized trusted-local observations, never normalized REA evidence.
//! This is not a sandbox: the selected program retains the operator's host permissions.
use crate::observation_json::StrictValue;
use anyhow::{ensure, Context, Result};
use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;

const SOURCE_BYTES: u64 = 64 * 1024 * 1024;
const NODE_BYTES: u64 = 256 * 1024 * 1024;
const MANIFEST_BYTES: u64 = 65536;

#[derive(Clone, Debug, Parser)]
pub struct ObservationConfig {
    #[arg(long)]
    pub node: PathBuf,
    #[arg(long)]
    pub source_root: PathBuf,
    #[arg(long)]
    pub entry: PathBuf,
    #[arg(long)]
    pub probes: PathBuf,
    #[arg(long)]
    pub probes_sha256: String,
    #[arg(long)]
    pub source_sha256: String,
    #[arg(long)]
    pub output: PathBuf,
    #[arg(long)]
    pub trusted_local_execution: bool,
    #[arg(long, default_value_t = 30000)]
    pub deadline_ms: u64,
    #[arg(long, default_value_t = 300000)]
    pub total_deadline_ms: u64,
    #[arg(long, default_value_t = 65536)]
    pub stdout_bytes: usize,
    #[arg(long, default_value_t = 8192)]
    pub stderr_bytes: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: String,
    visibility: String,
    probes: Vec<Probe>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    id: String,
    input: Value,
}

#[derive(Debug, Serialize)]
pub struct ObservationLimits {
    pub deadline_ms: u64,
    pub total_deadline_ms: u64,
    pub stdout_bytes: usize,
    pub stderr_bytes: usize,
    pub heap_mb: usize,
    pub repeats: usize,
    pub max_probes: usize,
    pub max_source_entries: usize,
    pub max_source_bytes: u64,
    pub max_manifest_bytes: u64,
    pub max_input_bytes: usize,
    pub max_node_bytes: u64,
}
#[derive(Debug, Serialize)]
pub struct ObservationRun {
    pub exit_code: i32,
    pub stdout_sha256: String,
    pub stderr_sha256: String,
    pub stdout_file: String,
    pub stderr_file: String,
}
#[derive(Debug, Serialize)]
pub struct ProbeObservation {
    pub id: String,
    pub input: Value,
    pub runs: Vec<ObservationRun>,
    pub stable: bool,
}
#[derive(Debug, Serialize)]
pub struct ObservationReceipt {
    pub schema: &'static str,
    pub state: &'static str,
    pub trusted_local_execution: bool,
    pub source_root: PathBuf,
    pub entry: PathBuf,
    pub node: PathBuf,
    pub source_sha256: String,
    pub probes_sha256: String,
    pub node_sha256: String,
    pub probe_manifest: PathBuf,
    pub limits: ObservationLimits,
    pub probes: Vec<ProbeObservation>,
    pub integrity_verified: bool,
    pub error: Option<String>,
    pub builder_executed: bool,
    pub operator_approved: bool,
    pub general_equivalence: bool,
    pub elapsed_ms: u64,
    pub limitations: Vec<&'static str>,
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ordinary(path: &Path) -> Result<fs::Metadata> {
    let metadata = fs::symlink_metadata(path)?;
    ensure!(
        !metadata.file_type().is_symlink(),
        "symlink rejected: {}",
        path.display()
    );
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            metadata.file_attributes() & 0x400 == 0,
            "reparse point rejected: {}",
            path.display()
        );
    }
    ensure!(
        metadata.is_dir() || metadata.is_file(),
        "special file rejected"
    );
    Ok(metadata)
}
fn canonical(path: &Path, directory: bool) -> Result<PathBuf> {
    ensure!(
        path.is_absolute(),
        "absolute path required: {}",
        path.display()
    );
    ensure!(
        !path.components().any(|c| matches!(c, Component::ParentDir)),
        "parent traversal rejected"
    );
    for ancestor in path.ancestors() {
        ordinary(ancestor)?;
    }
    ensure!(
        ordinary(path)?.is_dir() == directory,
        "wrong path type: {}",
        path.display()
    );
    Ok(fs::canonicalize(path)?)
}
fn bounded_read(path: &Path, limit: u64) -> Result<Vec<u8>> {
    canonical(path, false)?;
    ensure!(ordinary(path)?.len() <= limit, "file byte limit exceeded");
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "file grew beyond byte limit");
    Ok(bytes)
}
fn file_hash(path: &Path, limit: u64) -> Result<String> {
    canonical(path, false)?;
    ensure!(ordinary(path)?.len() <= limit, "file byte limit exceeded");
    let mut file = fs::File::open(path)?.take(limit + 1);
    let mut hasher = Sha256::new();
    let mut bytes = 0;
    let mut chunk = [0_u8; 65536];
    loop {
        let n = file.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        ensure!(bytes <= limit, "file grew beyond byte limit");
        hasher.update(&chunk[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}
fn valid_pin(pin: &str) -> bool {
    pin.len() == 64
        && pin
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn disjoint(a: &Path, b: &Path) -> bool {
    !a.starts_with(b) && !b.starts_with(a)
}

struct Admission {
    source: PathBuf,
    entry: PathBuf,
    node: PathBuf,
    probes: PathBuf,
    output: PathBuf,
    bytes: Vec<u8>,
    manifest: Manifest,
    node_hash: String,
}
fn admit(config: &ObservationConfig) -> Result<Admission> {
    ensure!(
        config.trusted_local_execution,
        "--trusted-local-execution is required"
    );
    ensure!(
        valid_pin(&config.source_sha256) && valid_pin(&config.probes_sha256),
        "pins must be lowercase SHA-256"
    );
    ensure!(
        (1..=300000).contains(&config.deadline_ms)
            && (1..=300000).contains(&config.total_deadline_ms),
        "deadline out of range"
    );
    ensure!(
        (1..=65536).contains(&config.stdout_bytes) && (1..=8192).contains(&config.stderr_bytes),
        "output limit out of range"
    );
    let source = canonical(&config.source_root, true)?;
    ensure!(
        !config.entry.as_os_str().is_empty()
            && config
                .entry
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
        "entry must be a relative normal path"
    );
    let entry = canonical(&source.join(&config.entry), false)?;
    ensure!(entry.starts_with(&source), "entry escaped source");
    let probes = canonical(&config.probes, false)?;
    ensure!(
        !probes.starts_with(&source),
        "probe manifest must be outside source"
    );
    ensure!(config.output.is_absolute(), "absolute output required");
    ensure!(
        config
            .output
            .components()
            .all(|c| !matches!(c, Component::ParentDir | Component::CurDir)),
        "output traversal rejected"
    );
    let parent = canonical(
        config.output.parent().context("output parent required")?,
        true,
    )?;
    let output = parent.join(
        config
            .output
            .file_name()
            .context("new output filename required")?,
    );
    ensure!(
        fs::symlink_metadata(&output).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound),
        "output must not exist"
    );
    ensure!(
        disjoint(&output, &source) && !probes.starts_with(&output),
        "output overlaps protected input"
    );
    let node = canonical(&config.node, false)?;
    ensure!(
        !node.starts_with(&source) && disjoint(&node, &output),
        "Node overlaps source/output"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            ordinary(&node)?.permissions().mode() & 0o111 != 0,
            "Node must be executable"
        );
    }
    #[cfg(windows)]
    ensure!(
        node.extension()
            .is_some_and(|v| v.eq_ignore_ascii_case("exe")),
        "Node must be an ordinary executable"
    );
    let bytes = bounded_read(&probes, MANIFEST_BYTES)?;
    ensure!(
        hash(&bytes) == config.probes_sha256,
        "probe manifest pin mismatch"
    );
    let unique: StrictValue = serde_json::from_slice(&bytes)?;
    let manifest: Manifest = serde_json::from_value(unique.0)?;
    ensure!(
        manifest.schema == "ghost-ree-public-probes-v1"
            && manifest.visibility == "public-discovery",
        "public discovery manifest required"
    );
    ensure!(
        !manifest.probes.is_empty() && manifest.probes.len() <= 16,
        "1..=16 probes required"
    );
    let mut ids = HashSet::new();
    for probe in &manifest.probes {
        ensure!(
            !probe.id.is_empty()
                && probe.id.len() <= 64
                && probe
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
                && ids.insert(&probe.id),
            "invalid/duplicate probe id"
        );
        ensure!(
            serde_json::to_vec(&probe.input)?.len() <= 4096,
            "input exceeds 4096 bytes"
        );
    }
    ensure!(
        crate::reconstruction::source_digest(&source, 4096, SOURCE_BYTES)? == config.source_sha256,
        "source pin mismatch"
    );
    let node_hash = file_hash(&node, NODE_BYTES)?;
    Ok(Admission {
        source,
        entry,
        node,
        probes,
        output,
        bytes,
        manifest,
        node_hash,
    })
}
fn recheck(
    admission: &Admission,
    config: &ObservationConfig,
    receipt: &ObservationReceipt,
) -> Result<()> {
    ensure!(
        crate::reconstruction::source_digest(&admission.source, 4096, SOURCE_BYTES)?
            == config.source_sha256,
        "source changed during observation"
    );
    ensure!(
        hash(&bounded_read(&admission.probes, MANIFEST_BYTES)?) == config.probes_sha256,
        "probe manifest changed during observation"
    );
    ensure!(
        file_hash(&admission.node, NODE_BYTES)? == admission.node_hash,
        "Node changed during observation"
    );
    ensure!(
        hash(&bounded_read(
            &admission.output.join("probe-manifest.json"),
            MANIFEST_BYTES
        )?) == config.probes_sha256,
        "retained probe manifest changed"
    );
    for probe in &receipt.probes {
        for run in &probe.runs {
            ensure!(
                hash(&bounded_read(
                    &admission.output.join(&run.stdout_file),
                    config.stdout_bytes as u64
                )?) == run.stdout_sha256,
                "retained stdout changed"
            );
            ensure!(
                hash(&bounded_read(
                    &admission.output.join(&run.stderr_file),
                    config.stderr_bytes as u64
                )?) == run.stderr_sha256,
                "retained stderr changed"
            );
        }
    }
    Ok(())
}
fn remaining(start: Instant, config: &ObservationConfig) -> Result<Duration> {
    let duration = Duration::from_millis(config.total_deadline_ms)
        .checked_sub(start.elapsed())
        .context("total deadline exceeded")?;
    ensure!(!duration.is_zero(), "total deadline exceeded");
    Ok(duration)
}
// Node on Windows does not accept Rust's canonical verbatim path as a script name.
// Only ordinary drive/UNC paths admitted above are converted, never device namespaces.
fn script_argument(path: &Path) -> Result<PathBuf> {
    #[cfg(windows)]
    {
        use std::path::Prefix;
        match path.components().next() {
            Some(Component::Prefix(prefix)) => match prefix.kind() {
                Prefix::VerbatimDisk(_) => {
                    return Ok(PathBuf::from(
                        path.to_str()
                            .context("non-Unicode script path")?
                            .strip_prefix(r"\\?\")
                            .context("invalid verbatim path")?,
                    ))
                }
                Prefix::VerbatimUNC(server, share) => {
                    let mut ordinary = PathBuf::from(r"\\");
                    ordinary.push(server);
                    ordinary.push(share);
                    for component in path.components().skip(2) {
                        ordinary.push(component.as_os_str());
                    }
                    return Ok(ordinary);
                }
                Prefix::Disk(_) | Prefix::UNC(_, _) => {}
                _ => anyhow::bail!("device script path rejected"),
            },
            _ => anyhow::bail!("absolute script path required"),
        }
    }
    Ok(path.to_path_buf())
}
async fn capture(
    admission: &Admission,
    config: &ObservationConfig,
    start: Instant,
    receipt: &mut ObservationReceipt,
) -> Result<()> {
    for (index, probe) in admission.manifest.probes.iter().enumerate() {
        receipt.probes.push(ProbeObservation {
            id: probe.id.clone(),
            input: probe.input.clone(),
            runs: Vec::new(),
            stable: false,
        });
        for repeat in 0..2 {
            let deadline = remaining(start, config)?.min(Duration::from_millis(config.deadline_ms));
            let mut command = Command::new(&admission.node);
            command.env_clear().current_dir(&admission.source);
            #[cfg(windows)]
            if let Some(root) = std::env::var_os("SystemRoot") {
                command.env("SystemRoot", root);
            }
            command
                .arg("--max-old-space-size=128")
                .arg("--")
                .arg(script_argument(&admission.entry)?)
                .arg(serde_json::to_string(&probe.input)?);
            let output = ghost_process::output_with_limits(
                &mut command,
                deadline,
                ghost_process::OutputLimits {
                    stdout_bytes: config.stdout_bytes,
                    stderr_bytes: config.stderr_bytes,
                },
            )
            .await?;
            let exit_code = output
                .status
                .code()
                .context("numeric process exit code required")?;
            let stdout_file = format!("{index}-{repeat}.stdout");
            let stderr_file = format!("{index}-{repeat}.stderr");
            crate::scope::atomic_write(&admission.output, &stdout_file, &output.stdout)?;
            crate::scope::atomic_write(&admission.output, &stderr_file, &output.stderr)?;
            receipt.probes[index].runs.push(ObservationRun {
                exit_code,
                stdout_sha256: hash(&output.stdout),
                stderr_sha256: hash(&output.stderr),
                stdout_file,
                stderr_file,
            });
            remaining(start, config)?;
        }
        let runs = &receipt.probes[index].runs;
        receipt.probes[index].stable = runs[0].exit_code == runs[1].exit_code
            && runs[0].stdout_sha256 == runs[1].stdout_sha256
            && runs[0].stderr_sha256 == runs[1].stderr_sha256;
    }
    Ok(())
}
/// Admission errors have no filesystem side effects. Once admitted, failures retain
/// a terminal failed receipt. Abrupt interruption leaves the initial failed receipt.
pub async fn observe(config: &ObservationConfig) -> Result<ObservationReceipt> {
    let start = Instant::now();
    let admission = admit(config)?;
    remaining(start, config)?;
    let mut receipt = ObservationReceipt {
        schema:"ghost-ree-observations-v1",state:"failed",trusted_local_execution:true,
        source_root:admission.source.clone(),entry:admission.entry.clone(),node:admission.node.clone(),
        source_sha256:config.source_sha256.clone(),probes_sha256:config.probes_sha256.clone(),node_sha256:admission.node_hash.clone(),probe_manifest:admission.probes.clone(),
        limits:ObservationLimits {deadline_ms:config.deadline_ms,total_deadline_ms:config.total_deadline_ms,stdout_bytes:config.stdout_bytes,stderr_bytes:config.stderr_bytes,heap_mb:128,repeats:2,max_probes:16,max_source_entries:4096,max_source_bytes:SOURCE_BYTES,max_manifest_bytes:MANIFEST_BYTES,max_input_bytes:4096,max_node_bytes:NODE_BYTES},
        probes:Vec::new(),integrity_verified:false,error:Some("capture interrupted or incomplete".into()),builder_executed:false,operator_approved:false,general_equivalence:false,elapsed_ms:0,
        limitations:vec!["Trusted-local execution is not a hostile-code sandbox or filesystem/network isolation.","Finite public observations do not establish requirements, approval, holdout correctness or general equivalence.","Before/after byte and directory inventories do not detect transient restored mutations, metadata/permission changes or eliminate TOCTOU races.","Guarded cleanup is not independent proof that every descendant exited.","Output overflow or capture failure may leave no bytes from the failed invocation."],
    };
    fs::create_dir(&admission.output)?;
    crate::scope::atomic_write(
        &admission.output,
        "receipt.json",
        &serde_json::to_vec_pretty(&receipt)?,
    )?;
    let result = async {
        crate::scope::atomic_write(&admission.output, "probe-manifest.json", &admission.bytes)?;
        capture(&admission, config, start, &mut receipt).await?;
        recheck(&admission, config, &receipt)?;
        remaining(start, config)?;
        Ok::<(), anyhow::Error>(())
    }
    .await;
    match result {
        Ok(()) => {
            receipt.state = "complete";
            receipt.integrity_verified = true;
            receipt.error = None;
        }
        Err(error) => {
            receipt.error = Some(format!("{error:#}"));
        }
    }
    receipt.elapsed_ms = start.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
    crate::scope::atomic_write(
        &admission.output,
        "receipt.json",
        &serde_json::to_vec_pretty(&receipt)?,
    )?;
    if let Err(error) = remaining(start, config) {
        receipt.state = "failed";
        receipt.integrity_verified = false;
        receipt.error = Some(format!("{error:#}"));
        receipt.elapsed_ms = start.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
        crate::scope::atomic_write(
            &admission.output,
            "receipt.json",
            &serde_json::to_vec_pretty(&receipt)?,
        )?;
    }
    Ok(receipt)
}
