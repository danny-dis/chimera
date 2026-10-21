//! Operator-authorized, bounded local scenario verification, not a hostile-code
//! sandbox or a proof of general equivalence. Evidence authentication is limited
//! to the selected-field contract accepted by `evidence::summarize`.
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;

#[derive(Debug, Clone)]
pub struct VerificationConfig {
    pub node: PathBuf,
    pub protected_root: PathBuf,
    pub approved_obligations_sha256: String,
    pub evaluator_sha256: String,
    pub deadline_ms: u64,
    pub total_deadline_ms: u64,
    pub stdout_bytes: usize,
    pub stderr_bytes: usize,
    pub heap_mb: u32,
    pub max_files: usize,
    pub max_source_bytes: u64,
    pub max_scenarios: usize,
}

#[derive(Debug, Clone)]
pub struct VerificationRequest {
    pub trusted_local_execution: bool,
    pub original_root: PathBuf,
    pub original_entry: PathBuf,
    pub candidate_root: PathBuf,
    pub candidate_entry: PathBuf,
    pub obligations: PathBuf,
    pub evaluator: PathBuf,
    pub evidence: PathBuf,
    pub work_dir: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationState {
    Passed,
    Failed,
    Inconclusive,
}

/// Empty digest fields mean capture failed; `errors` contains the exact reason.
/// They never count as verified integrity, even if both captures fail alike.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IntegritySnapshot {
    pub original_source_sha256: String,
    pub candidate_source_sha256: String,
    pub protected_source_sha256: String,
    pub obligations_sha256: String,
    pub evaluator_sha256: String,
    pub evidence_sha256: String,
    pub node_identity: String,
    pub errors: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ScenarioReceipt {
    pub id: String,
    pub obligation_id: String,
    pub input: Value,
    pub expected: Value,
    pub original_output: Option<Value>,
    pub candidate_output: Option<Value>,
    pub original_matches: Option<bool>,
    pub candidate_matches: Option<bool>,
    pub original_stdout_sha256: Option<String>,
    pub original_stderr_sha256: Option<String>,
    pub candidate_stdout_sha256: Option<String>,
    pub candidate_stderr_sha256: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Receipt {
    pub schema_version: u32,
    pub run_identity: RunIdentity,
    pub effective_limits: EffectiveLimits,
    pub state: VerificationState,
    pub scenarios: Vec<ScenarioReceipt>,
    pub before: IntegritySnapshot,
    pub after: IntegritySnapshot,
    pub general_equivalence: bool,
    pub integrity_verified: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RunIdentity {
    pub original_root: PathBuf,
    pub candidate_root: PathBuf,
    pub protected_root: PathBuf,
    pub original_entry: PathBuf,
    pub candidate_entry: PathBuf,
    pub obligations: PathBuf,
    pub evaluator: PathBuf,
    pub evidence: PathBuf,
    pub node: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct EffectiveLimits {
    pub deadline_ms: u64,
    pub total_deadline_ms: u64,
    pub stdout_bytes: usize,
    pub stderr_bytes: usize,
    pub heap_mb: u32,
    pub max_files: usize,
    pub max_source_bytes: u64,
    pub max_scenarios: usize,
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn inventory_config(root: &Path, max_files: usize, max_bytes: u64) -> crate::Config {
    crate::Config {
        node: root.join("unused-node"),
        dispatcher: root.join("unused-dispatcher"),
        expected_version: "6.4.0".into(),
        deadline_ms: 30000,
        stdout_bytes: 65536,
        stderr_bytes: 8192,
        heap_mb: 64,
        max_files,
        max_input_bytes: max_bytes,
    }
}

fn ordinary(path: &Path) -> Result<fs::Metadata> {
    let metadata =
        fs::symlink_metadata(path).with_context(|| format!("inspect {}", path.display()))?;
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
        "special file rejected: {}",
        path.display()
    );
    Ok(metadata)
}

fn check_ancestors(path: &Path) -> Result<()> {
    ensure!(
        path.is_absolute(),
        "absolute path required: {}",
        path.display()
    );
    for ancestor in path.ancestors() {
        ordinary(ancestor)?;
    }
    Ok(())
}

fn directory(path: &Path) -> Result<PathBuf> {
    check_ancestors(path)?;
    ensure!(
        ordinary(path)?.is_dir(),
        "directory required: {}",
        path.display()
    );
    fs::canonicalize(path).with_context(|| format!("canonicalize {}", path.display()))
}

/// Hash the deterministic serialized inventory, including root and empty
/// directories. Limits apply to all entries and aggregate file contents.
pub fn source_digest(root: &Path, max_files: usize, max_bytes: u64) -> Result<String> {
    let root = directory(root)?;
    let config = inventory_config(&root, max_files, max_bytes);
    crate::scope::validate_config(&config)?;
    Ok(hash(&serde_json::to_vec(&crate::scope::inventory(
        &root, &config,
    )?)?))
}

fn disjoint(a: &Path, b: &Path) -> bool {
    !a.starts_with(b) && !b.starts_with(a)
}

fn protected_file(path: &Path, root: &Path) -> Result<PathBuf> {
    check_ancestors(path)?;
    ensure!(
        ordinary(path)?.is_file(),
        "regular file required: {}",
        path.display()
    );
    let path = fs::canonicalize(path)?;
    ensure!(
        path.starts_with(root),
        "protected file outside protected root: {}",
        path.display()
    );
    Ok(path)
}

fn entry(root: &Path, relative: &Path) -> Result<PathBuf> {
    ensure!(
        !relative.as_os_str().is_empty()
            && relative
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
        "entry must be a nonempty relative path without traversal"
    );
    let path = root.join(relative);
    check_ancestors(&path)?;
    ensure!(
        ordinary(&path)?.is_file(),
        "entry is not a regular file: {}",
        path.display()
    );
    let canonical = fs::canonicalize(&path)?;
    ensure!(canonical.starts_with(root), "entry escapes source root");
    Ok(canonical)
}

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>> {
    ensure!(
        ordinary(path)?.len() <= limit,
        "file byte quota exceeded: {}",
        path.display()
    );
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= limit,
        "file grew beyond byte quota: {}",
        path.display()
    );
    Ok(bytes)
}

fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str> {
    let s = value
        .get(name)
        .and_then(Value::as_str)
        .with_context(|| format!("missing string {name}"))?;
    ensure!(!s.trim().is_empty(), "empty {name}");
    Ok(s)
}

fn digest_field<'a>(value: &'a Value, name: &str) -> Result<&'a str> {
    let s = text(value, name)?;
    ensure!(valid_digest(s), "invalid SHA-256 {name}");
    Ok(s)
}

struct Prepared {
    original: PathBuf,
    candidate: PathBuf,
    protected: PathBuf,
    original_entry: PathBuf,
    candidate_entry: PathBuf,
    obligations: PathBuf,
    evaluator: PathBuf,
    evidence: PathBuf,
    work: PathBuf,
    node: PathBuf,
    scenarios: Vec<Value>,
}

fn node_identity(path: &Path) -> Result<String> {
    check_ancestors(path)?;
    let metadata = ordinary(path)?;
    ensure!(metadata.is_file(), "Node must be a regular file");
    // Metadata identity is intentionally not executable-content attestation.
    Ok(format!(
        "{};bytes={};modified={:?}",
        path.display(),
        metadata.len(),
        metadata.modified()?
    ))
}

fn snapshot(config: &VerificationConfig, p: &Prepared) -> IntegritySnapshot {
    fn capture(result: Result<String>, label: &str, errors: &mut Vec<String>) -> String {
        match result {
            Ok(value) => value,
            Err(error) => {
                errors.push(format!("{label}: {error:#}"));
                String::new()
            }
        }
    }
    let mut errors = Vec::new();
    let original_source_sha256 = capture(
        source_digest(&p.original, config.max_files, config.max_source_bytes),
        "original inventory",
        &mut errors,
    );
    let candidate_source_sha256 = capture(
        source_digest(&p.candidate, config.max_files, config.max_source_bytes),
        "candidate inventory",
        &mut errors,
    );
    let protected_source_sha256 = capture(
        source_digest(&p.protected, config.max_files, config.max_source_bytes),
        "protected inventory",
        &mut errors,
    );
    let obligations_sha256 = capture(
        checked_hash(&p.obligations, config.max_source_bytes),
        "obligations",
        &mut errors,
    );
    let evaluator_sha256 = capture(
        checked_hash(&p.evaluator, config.max_source_bytes),
        "evaluator",
        &mut errors,
    );
    let evidence_sha256 = capture(
        checked_hash(&p.evidence, config.max_source_bytes),
        "evidence",
        &mut errors,
    );
    let node_identity = capture(node_identity(&p.node), "Node identity", &mut errors);
    IntegritySnapshot {
        original_source_sha256,
        candidate_source_sha256,
        protected_source_sha256,
        obligations_sha256,
        evaluator_sha256,
        evidence_sha256,
        node_identity,
        errors,
    }
}

fn checked_hash(path: &Path, limit: u64) -> Result<String> {
    check_ancestors(path)?;
    crate::workflows::file_hash(path, limit)
}

fn prepare(
    config: &VerificationConfig,
    request: &VerificationRequest,
) -> Result<(Prepared, IntegritySnapshot)> {
    ensure!(
        request.trusted_local_execution,
        "explicit trusted-local execution authorization required"
    );
    ensure!(
        config.node.is_absolute(),
        "explicit absolute Node path required"
    );
    ensure!(
        valid_digest(&config.approved_obligations_sha256),
        "invalid approved obligations pin"
    );
    ensure!(
        valid_digest(&config.evaluator_sha256),
        "invalid evaluator pin"
    );
    ensure!(
        (1..=300000).contains(&config.deadline_ms),
        "deadline out of range"
    );
    ensure!(
        (1..=3600000).contains(&config.total_deadline_ms),
        "total deadline out of range"
    );
    ensure!(
        (1..=4096).contains(&config.max_scenarios),
        "scenario quota out of range"
    );
    let original = directory(&request.original_root)?;
    let candidate = directory(&request.candidate_root)?;
    let protected = directory(&config.protected_root)?;
    let mut bounds = inventory_config(&original, config.max_files, config.max_source_bytes);
    bounds.node = config.node.clone();
    bounds.deadline_ms = config.deadline_ms;
    bounds.stdout_bytes = config.stdout_bytes;
    bounds.stderr_bytes = config.stderr_bytes;
    bounds.heap_mb = config.heap_mb;
    crate::scope::validate_config(&bounds)?;
    ensure!(
        disjoint(&original, &candidate)
            && disjoint(&original, &protected)
            && disjoint(&candidate, &protected),
        "original, candidate and protected roots must be disjoint"
    );
    ensure!(
        request.work_dir.is_absolute(),
        "absolute work directory required"
    );
    ensure!(
        matches!(
            request.work_dir.components().next_back(),
            Some(Component::Normal(_))
        ),
        "invalid work directory"
    );
    let work_parent = directory(
        request
            .work_dir
            .parent()
            .context("work directory has no parent")?,
    )?;
    let work = work_parent.join(
        request
            .work_dir
            .file_name()
            .context("work directory has no filename")?,
    );
    ensure!(
        matches!(fs::symlink_metadata(&work), Err(ref e) if e.kind() == std::io::ErrorKind::NotFound),
        "work directory already exists or is inaccessible"
    );
    for root in [&original, &candidate, &protected] {
        ensure!(
            disjoint(&work, root),
            "work directory overlaps protected or source root"
        );
    }
    check_ancestors(&config.node)?;
    let node = fs::canonicalize(&config.node)?;
    node_identity(&node)?;
    for root in [&original, &candidate] {
        ensure!(
            !node.starts_with(root),
            "Node executable cannot be inside a mutable source root"
        );
    }
    ensure!(
        !node.starts_with(&work),
        "Node executable cannot be inside work directory"
    );
    let original_entry = entry(&original, &request.original_entry)?;
    let candidate_entry = entry(&candidate, &request.candidate_entry)?;
    let obligations = protected_file(&request.obligations, &protected)?;
    let evaluator = protected_file(&request.evaluator, &protected)?;
    let evidence = protected_file(&request.evidence, &protected)?;
    ensure!(
        obligations != evaluator && obligations != evidence && evaluator != evidence,
        "protected files must be distinct"
    );
    let obligations_bytes = read_bounded(&obligations, config.max_source_bytes)?;
    let evaluator_bytes = read_bounded(&evaluator, config.max_source_bytes)?;
    let evidence_bytes = read_bounded(&evidence, config.max_source_bytes)?;
    ensure!(
        hash(&obligations_bytes) == config.approved_obligations_sha256,
        "approved obligations pin mismatch"
    );
    ensure!(
        hash(&evaluator_bytes) == config.evaluator_sha256,
        "evaluator pin mismatch"
    );
    let approved: Value = serde_json::from_slice(&obligations_bytes)
        .context("malformed approved obligations JSON")?;
    ensure!(
        text(&approved, "schema")? == "ghost-ree-obligations-v1",
        "unsupported obligations schema"
    );
    text(&approved, "approved_by")?;
    let summary = crate::evidence::summarize(&evidence_bytes, &original)?;
    ensure!(
        text(&approved, "evidence_id")? == summary.evidence_id,
        "evidence ID mismatch"
    );
    ensure!(
        digest_field(&approved, "evidence_sha256")? == hash(&evidence_bytes),
        "retained evidence pin mismatch"
    );
    ensure!(
        digest_field(&approved, "artifact_sha256")? == summary.artifact_sha256,
        "artifact digest mismatch"
    );
    let original_digest = source_digest(&original, config.max_files, config.max_source_bytes)?;
    ensure!(
        digest_field(&approved, "source_sha256")? == original_digest,
        "original source pin mismatch"
    );
    let evidence_value: Value = serde_json::from_slice(&evidence_bytes)?;
    let list = approved
        .get("obligations")
        .and_then(Value::as_array)
        .context("missing obligations")?;
    ensure!(
        !list.is_empty() && list.len() <= config.max_scenarios,
        "obligation count out of range"
    );
    let mut obligation_ids = BTreeSet::new();
    for item in list {
        let id = text(item, "id")?;
        ensure!(
            obligation_ids.insert(id.to_owned()),
            "duplicate obligation ID: {id}"
        );
        text(item, "statement")?;
        let pointer = text(item, "evidence_pointer")?;
        let selected = crate::handoff::validate_obligation_selection(&evidence_value, pointer)?;
        ensure!(
            digest_field(item, "evidence_value_sha256")? == hash(&serde_json::to_vec(selected)?),
            "evidence pointer digest mismatch: {pointer}"
        );
    }
    let evaluator_value: Value =
        serde_json::from_slice(&evaluator_bytes).context("malformed evaluator JSON")?;
    ensure!(
        text(&evaluator_value, "schema")? == "ghost-ree-scenarios-v1",
        "unsupported evaluator schema"
    );
    let scenarios = evaluator_value
        .get("scenarios")
        .and_then(Value::as_array)
        .context("missing scenarios")?;
    ensure!(
        !scenarios.is_empty() && scenarios.len() <= config.max_scenarios,
        "scenario count out of range"
    );
    let mut scenario_ids = BTreeSet::new();
    let mut covered = BTreeSet::new();
    for scenario in scenarios {
        let id = text(scenario, "id")?;
        ensure!(scenario_ids.insert(id), "duplicate scenario ID: {id}");
        let obligation = text(scenario, "obligation_id")?;
        ensure!(
            obligation_ids.contains(obligation),
            "scenario references unapproved obligation: {obligation}"
        );
        covered.insert(obligation.to_owned());
        ensure!(
            scenario.get("input").is_some(),
            "scenario missing input: {id}"
        );
        ensure!(
            scenario.get("expected").is_some(),
            "scenario missing expected oracle: {id}"
        );
    }
    ensure!(
        covered == obligation_ids,
        "not every approved obligation is covered"
    );
    let p = Prepared {
        original,
        candidate,
        protected,
        original_entry,
        candidate_entry,
        obligations,
        evaluator,
        evidence,
        work,
        node,
        scenarios: scenarios.clone(),
    };
    let before = snapshot(config, &p);
    ensure!(
        before.errors.is_empty(),
        "pre-execution integrity capture failed: {}",
        before.errors.join("; ")
    );
    ensure!(
        before.original_source_sha256 == original_digest
            && before.obligations_sha256 == config.approved_obligations_sha256
            && before.evaluator_sha256 == config.evaluator_sha256
            && before.evidence_sha256 == summary.raw_sha256,
        "inputs changed during pre-execution validation"
    );
    Ok((p, before))
}

#[doc(hidden)]
#[derive(Default)]
pub struct VerificationTestHooks {
    pub elapsed_offset_ms: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub after_work_dir_created: Option<Box<dyn FnOnce() + Send>>,
    pub after_receipt_published: Option<Box<dyn FnOnce() + Send>>,
}
struct VerificationClock {
    started: Instant,
    offset: std::sync::Arc<std::sync::atomic::AtomicU64>,
}
impl VerificationClock {
    fn elapsed(&self) -> Duration {
        self.started.elapsed().saturating_add(Duration::from_millis(self.offset.load(std::sync::atomic::Ordering::SeqCst)))
    }
}
struct Run {
    value: Option<Value>,
    stdout_sha256: Option<String>,
    stderr_sha256: Option<String>,
    error: Option<String>,
}

// Node's script resolver mishandles verbatim Windows drive paths. Identity stays
// canonical in receipts; only the native command argument uses the Win32 spelling.
fn script_argument(path: &Path) -> Result<String> {
    let s = path.to_str().context("script path must be UTF-8")?;
    #[cfg(windows)]
    {
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            return Ok(format!(r"\\{}", rest));
        }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            return Ok(rest.to_owned());
        }
    }
    Ok(s.to_owned())
}

async fn run(
    config: &VerificationConfig,
    p: &Prepared,
    script: &Path,
    root: &Path,
    input: &Value,
    prefix: &str,
    clock: &VerificationClock,
) -> Run {
    let result: Result<(Value, String, String)> = async {
        let remaining = Duration::from_millis(config.total_deadline_ms)
            .checked_sub(clock.elapsed())
            .context("total verification deadline exceeded")?;
        ensure!(!remaining.is_zero(), "total verification deadline exceeded");
        let mut command = Command::new(&p.node);
        command
            .env_clear()
            .current_dir(root)
            .arg(format!("--max-old-space-size={}", config.heap_mb))
            .arg("--")
            .arg(script_argument(script)?)
            .arg(serde_json::to_string(input)?);
        // Only the OS bootstrap variable is passed on Windows, never PATH,
        // NODE_OPTIONS, NODE_PATH or provider credentials.
        #[cfg(windows)]
        if let Some(system_root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", system_root);
        }
        let output = ghost_process::output_with_limits(
            &mut command,
            remaining.min(Duration::from_millis(config.deadline_ms)),
            ghost_process::OutputLimits {
                stdout_bytes: config.stdout_bytes,
                stderr_bytes: config.stderr_bytes,
            },
        )
        .await
        .with_context(|| format!("{prefix}: execution"))?;
        crate::scope::atomic_write(&p.work, &format!("{prefix}.stdout"), &output.stdout)?;
        crate::scope::atomic_write(&p.work, &format!("{prefix}.stderr"), &output.stderr)?;
        ensure!(
            output.status.success(),
            "{prefix}: nonzero exit {}; stderr={}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        let value: Value = serde_json::from_slice(&output.stdout)
            .with_context(|| format!("{prefix}: malformed JSON stdout"))?;
        ensure!(
            clock.elapsed() < Duration::from_millis(config.total_deadline_ms),
            "total verification deadline exceeded"
        );
        Ok((value, hash(&output.stdout), hash(&output.stderr)))
    }
    .await;
    match result {
        Ok((value, stdout, stderr)) => Run {
            value: Some(value),
            stdout_sha256: Some(stdout),
            stderr_sha256: Some(stderr),
            error: None,
        },
        Err(error) => Run {
            value: None,
            stdout_sha256: None,
            stderr_sha256: None,
            error: Some(format!("{error:#}")),
        },
    }
}

fn check_integrity(receipt: &mut Receipt, config: &VerificationConfig, p: &Prepared) -> bool {
    receipt.after = snapshot(config, p);
    let mut stream_errors = Vec::new();
    for (index, row) in receipt.scenarios.iter().enumerate() {
        for (suffix, expected, quota) in [
            (
                "original.stdout",
                &row.original_stdout_sha256,
                config.stdout_bytes,
            ),
            (
                "original.stderr",
                &row.original_stderr_sha256,
                config.stderr_bytes,
            ),
            (
                "candidate.stdout",
                &row.candidate_stdout_sha256,
                config.stdout_bytes,
            ),
            (
                "candidate.stderr",
                &row.candidate_stderr_sha256,
                config.stderr_bytes,
            ),
        ] {
            if let Some(expected) = expected {
                let path = p.work.join(format!("{index:04}-{suffix}"));
                if checked_hash(&path, quota as u64).as_ref().ok() != Some(expected) {
                    stream_errors.push(format!(
                        "retained stream integrity changed: {index:04}-{suffix}"
                    ));
                }
            }
        }
    }
    receipt.integrity_verified = receipt.integrity_verified
        && receipt.after.errors.is_empty()
        && receipt.before == receipt.after;
    if !receipt.integrity_verified {
        receipt.state = VerificationState::Inconclusive;
        let mut changed = Vec::new();
        if receipt.before.original_source_sha256 != receipt.after.original_source_sha256 {
            changed.push("original source inventory");
        }
        if receipt.before.candidate_source_sha256 != receipt.after.candidate_source_sha256 {
            changed.push("candidate source inventory");
        }
        if receipt.before.protected_source_sha256 != receipt.after.protected_source_sha256 {
            changed.push("protected inventory");
        }
        if receipt.before.obligations_sha256 != receipt.after.obligations_sha256 {
            changed.push("obligations");
        }
        if receipt.before.evaluator_sha256 != receipt.after.evaluator_sha256 {
            changed.push("evaluator");
        }
        if receipt.before.evidence_sha256 != receipt.after.evidence_sha256 {
            changed.push("evidence");
        }
        if receipt.before.node_identity != receipt.after.node_identity {
            changed.push("Node metadata identity");
        }
        let mutation = format!(
            "integrity changed: {}; capture errors: {}",
            changed.join(", "),
            receipt.after.errors.join("; ")
        );
        receipt.error = Some(match receipt.error.take() {
            Some(existing) => format!("{existing}; {mutation}"),
            None => mutation,
        });
    }
    if !stream_errors.is_empty() {
        receipt.integrity_verified = false;
        receipt.state = VerificationState::Inconclusive;
        let message = stream_errors.join("; ");
        receipt.error = Some(match receipt.error.take() {
            Some(existing) => format!("{existing}; {message}"),
            None => message,
        });
    }
    receipt.integrity_verified
}

/// All authorization, evidence/obligation bindings, quotas and scenarios are
/// validated before creating `work_dir`. Runtime uncertainty is a receipt,
/// never an equivalence failure. Candidate values are considered only after
/// the original matches the separately pinned expected value for that scenario.
pub async fn verify(config: &VerificationConfig, request: &VerificationRequest) -> Result<Receipt> {
    verify_with_test_hooks(config, request, VerificationTestHooks::default()).await
}
#[doc(hidden)]
pub async fn verify_with_test_hooks(config: &VerificationConfig, request: &VerificationRequest, mut hooks: VerificationTestHooks) -> Result<Receipt> {
    let clock = VerificationClock { started: Instant::now(), offset: hooks.elapsed_offset_ms.clone() };
    let (p, before) = prepare(config, request)?;
    ensure!(
        clock.elapsed() < Duration::from_millis(config.total_deadline_ms),
        "total verification deadline exceeded during validation"
    );
    fs::create_dir(&p.work).context("create new verification work directory")?;
    if let Some(callback) = hooks.after_work_dir_created.take() { callback(); }
    let mut receipt = Receipt {
        schema_version: 1,
        run_identity: RunIdentity {
            original_root: p.original.clone(),
            candidate_root: p.candidate.clone(),
            protected_root: p.protected.clone(),
            original_entry: p.original_entry.clone(),
            candidate_entry: p.candidate_entry.clone(),
            obligations: p.obligations.clone(),
            evaluator: p.evaluator.clone(),
            evidence: p.evidence.clone(),
            node: p.node.clone(),
        },
        effective_limits: EffectiveLimits {
            deadline_ms: config.deadline_ms,
            total_deadline_ms: config.total_deadline_ms,
            stdout_bytes: config.stdout_bytes,
            stderr_bytes: config.stderr_bytes,
            heap_mb: config.heap_mb,
            max_files: config.max_files,
            max_source_bytes: config.max_source_bytes,
            max_scenarios: config.max_scenarios,
        },
        state: VerificationState::Passed,
        scenarios: Vec::new(),
        after: before.clone(),
        before,
        general_equivalence: false,
        integrity_verified: true,
        error: None,
    };
    let initially_intact = check_integrity(&mut receipt, config, &p);
    for (index, scenario) in p.scenarios.iter().enumerate() {
        if !initially_intact {
            break;
        }
        let mut row = ScenarioReceipt {
            id: text(scenario, "id")?.to_owned(),
            obligation_id: text(scenario, "obligation_id")?.to_owned(),
            input: scenario["input"].clone(),
            expected: scenario["expected"].clone(),
            original_output: None,
            candidate_output: None,
            original_matches: None,
            candidate_matches: None,
            original_stdout_sha256: None,
            original_stderr_sha256: None,
            candidate_stdout_sha256: None,
            candidate_stderr_sha256: None,
            error: None,
        };
        let original = run(
            config,
            &p,
            &p.original_entry,
            &p.original,
            &row.input,
            &format!("{index:04}-original"),
            &clock,
        )
        .await;
        row.original_stdout_sha256 = original.stdout_sha256;
        row.original_stderr_sha256 = original.stderr_sha256;
        row.original_output = original.value;
        row.original_matches = row
            .original_output
            .as_ref()
            .map(|value| value == &row.expected);
        row.error = original.error;
        if row.error.is_none() && row.original_matches != Some(true) {
            row.error = Some(format!("scenario {}: original disagrees with protected expected oracle; expected={}, actual={}",
                row.id, row.expected, row.original_output.as_ref().unwrap_or(&Value::Null)));
        }
        if let Some(error) = &row.error {
            receipt.state = VerificationState::Inconclusive;
            receipt.error = Some(error.clone());
        }
        let intact = check_integrity(&mut receipt, config, &p);
        if row.error.is_some() || !intact {
            if row.error.is_none() {
                row.error = receipt.error.clone();
            }
            receipt.scenarios.push(row);
            break;
        }
        let candidate = run(
            config,
            &p,
            &p.candidate_entry,
            &p.candidate,
            &row.input,
            &format!("{index:04}-candidate"),
            &clock,
        )
        .await;
        row.candidate_stdout_sha256 = candidate.stdout_sha256;
        row.candidate_stderr_sha256 = candidate.stderr_sha256;
        row.candidate_output = candidate.value;
        row.candidate_matches = row
            .candidate_output
            .as_ref()
            .map(|value| value == &row.expected);
        row.error = candidate.error;
        if let Some(error) = &row.error {
            receipt.state = VerificationState::Inconclusive;
            receipt.error = Some(error.clone());
        } else if row.candidate_matches == Some(false) {
            receipt.state = VerificationState::Failed;
        }
        let intact = check_integrity(&mut receipt, config, &p);
        if !intact && row.error.is_none() {
            row.error = receipt.error.clone();
        }
        let stop = row.error.is_some() || !intact;
        receipt.scenarios.push(row);
        if stop {
            break;
        }
    }
    // A final independent read catches changes after the last per-run check.
    check_integrity(&mut receipt, config, &p);
    if clock.elapsed() >= Duration::from_millis(config.total_deadline_ms) {
        receipt.state = VerificationState::Inconclusive;
        let error = "total verification deadline exceeded";
        receipt.error = Some(match receipt.error.take() {
            Some(existing) => format!("{existing}; {error}"),
            None => error.to_owned(),
        });
    }
    let bytes = serde_json::to_vec_pretty(&receipt)?;
    if let Err(error) = crate::scope::atomic_write(&p.work, "receipt.json", &bytes) {
        return Err(error).context("publish terminal comparison receipt");
    }
    if let Some(callback) = hooks.after_receipt_published.take() { callback(); }
    // Publication and its final independent integrity read consume the same
    // operation budget as execution. Neither may leave a stale passed receipt.
    check_integrity(&mut receipt, config, &p);
    if clock.elapsed() >= Duration::from_millis(config.total_deadline_ms) {
        receipt.state = VerificationState::Inconclusive;
        let error = "total verification deadline exceeded during receipt publication";
        receipt.error = Some(match receipt.error.take() {
            Some(existing) => format!("{existing}; {error}"),
            None => error.to_owned(),
        });
    }
    let final_bytes = serde_json::to_vec_pretty(&receipt)?;
    if final_bytes != bytes {
        if let Err(error) = crate::scope::atomic_write(&p.work, "receipt.json", &final_bytes) {
            // Preserve the obsolete receipt under an explicitly nonterminal name
            // rather than allowing read-back to mistake it for a valid result.
            fs::rename(p.work.join("receipt.json"), p.work.join("receipt.publication_failed.json"))
                .context("invalidate stale comparison receipt after publication failure")?;
            return Err(error).context("publish corrected terminal comparison receipt");
        }
    }
    Ok(receipt)
}
