//! Preparation only: no dispatch, application save or effect-marker mutation.
//! Cooperative filesystem checks are not an atomic hostile-writer/rollback fence.
use super::{
    candidate,
    journal::{atomic_write, Journal},
    publication_ledger::{FilePin, Ledger, Outcome},
    publication_protocol::SourceIdentity,
    NodeState, Plan, WorkflowState,
};
use ghost_core::{
    error::{Error, Result},
    ids::JobId,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    pub(super) schema_version: u32,
    pub(super) source: SourceIdentity,
    pub(super) target: String,
    pub(super) ref_name: String,
    pub(super) attempt_dir: PathBuf,
    pub(super) readback_path: PathBuf,
    pub(super) native_state: FilePin,
    pub(super) native_final_stdout: FilePin,
    pub(super) native_final_stderr: FilePin,
}

pub(super) struct Prepared {
    request: Request,
    bytes: Vec<u8>,
    path: PathBuf,
    fingerprint: String,
    attempt: JobId,
}
impl Prepared {
    pub(super) fn request(&self) -> &Request {
        &self.request
    }
    pub(super) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub(super) fn path(&self) -> &Path {
        &self.path
    }
    pub(super) fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
    pub(super) fn attempt(&self) -> JobId {
        self.attempt
    }
}

/// Requires the held Journal and a durably completed, not-yet-accepted app.
pub(super) async fn prepare_publication(
    plan: &Plan,
    journal: &Journal,
    state: &WorkflowState,
) -> Result<(Prepared, Ledger)> {
    if state.accepted {
        return Err(invalid(
            "fresh publication preparation requires accepted=false",
        ));
    }
    let source = validate(plan, journal, state).await?;
    let path = journal.root.join("publication-request.json");
    let ledger_path = journal.root.join("publication-state.json");
    let reservation = journal.root.join("publication-attempt");
    if !present(&path)? {
        if present(&ledger_path)? || present(&reservation)? {
            return Err(invalid(
                "publication reservation collision; preserve evidence",
            ));
        }
        let root = wire_path(&journal.root)?;
        let mut accepted = state.clone();
        accepted.accepted = true;
        let attempt = JobId::new();
        let attempt_dir = root.join("publication-attempt").join(attempt.to_string());
        let policy = plan.publication.as_ref().unwrap();
        let request = Request {
            schema_version: 1,
            source,
            target: policy.target.clone(),
            ref_name: policy.ref_name.clone(),
            readback_path: attempt_dir.join("readback.json"),
            attempt_dir,
            native_state: pin_bytes(
                root.join("state.json"),
                &serde_json::to_vec_pretty(&accepted)?,
            ),
            native_final_stdout: file_pin(&root.join("final.stdout"))?,
            native_final_stderr: file_pin(&root.join("final.stderr"))?,
        };
        let bytes = serde_json::to_vec(&request)?;
        decode(&bytes)?;
        // The fixed exclusive parent makes requestless interrupted reservations
        // detectable without scanning/adopting any randomly named attempt.
        fs::create_dir(&reservation)?;
        fs::create_dir(reservation.join(attempt.to_string()))?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
    }
    let prepared = read_prepared(plan, journal, state, &validate(plan, journal, state).await?)?;
    let ledger = if present(&ledger_path)? {
        Ledger::open_existing(&ledger_path, prepared.fingerprint(), atomic_write)?
    } else {
        // A request-only interruption may complete Pending, never mint new pins.
        empty_attempt(&prepared.request.attempt_dir)?;
        Ledger::create_new(&ledger_path, prepared.fingerprint(), atomic_write)?
    };
    if ledger.outcome() != &Outcome::Pending {
        return Err(invalid(
            "publication is not Pending; fresh preparation refused",
        ));
    }
    empty_attempt(&prepared.request.attempt_dir)?;
    ledger.ensure_unchanged()?;
    Ok((prepared, ledger))
}

/// Accepted resume is existing-only. It grants no dispatch or outcome transition.
pub(super) async fn load_prepared_publication(
    plan: &Plan,
    journal: &Journal,
    state: &WorkflowState,
) -> Result<(Prepared, Ledger)> {
    if !state.accepted {
        return Err(invalid(
            "existing-only accepted publication load requires accepted=true",
        ));
    }
    let source = validate(plan, journal, state).await?;
    let prepared = read_prepared(plan, journal, state, &source)?;
    let ledger = Ledger::open_existing(
        &journal.root.join("publication-state.json"),
        prepared.fingerprint(),
        atomic_write,
    )?;
    match ledger.outcome() {
        Outcome::Running { attempt }
        | Outcome::Unknown { attempt, .. }
        | Outcome::Accepted { attempt, .. }
            if *attempt != prepared.attempt =>
        {
            return Err(invalid("publication ledger attempt differs from request"));
        }
        _ => {}
    }
    ledger.ensure_unchanged()?;
    Ok((prepared, ledger))
}

async fn validate(plan: &Plan, journal: &Journal, state: &WorkflowState) -> Result<SourceIdentity> {
    plan.ensure_unchanged()?;
    let policy = plan
        .publication
        .as_ref()
        .ok_or_else(|| invalid("publication policy required"))?;
    let name = policy.target.strip_prefix("zoey-bots/").unwrap_or("");
    if policy.ref_name != "refs/heads/main"
        || !name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
    {
        return Err(invalid("trusted helper supports new private apps at main with an alphanumeric repository name only"));
    }
    let mut contract = serde_json::to_value(plan)?;
    if let Some(execution) = state.contract.get("execution") {
        if execution != &serde_json::json!({"max_workers":2,"integration_checks":1}) {
            return Err(invalid("unsupported workflow execution contract"));
        }
        contract["execution"] = execution.clone();
    }
    if state.schema_version != 1
        || state.contract != contract
        || state.aborted.is_some()
        || state.nodes.len() != plan.nodes.len()
        || plan.nodes.iter().any(|n| !state.nodes.contains_key(&n.id))
        || !state
            .nodes
            .values()
            .chain(std::iter::once(&state.final_state))
            .all(|n| matches!(n, NodeState::Accepted { .. }))
    {
        return Err(invalid(
            "publication requires the exact completed native application contract",
        ));
    }
    for repo in [&state.origin_repo, &state.current_repo].into_iter().chain(
        state.nodes.values().filter_map(|n| match n {
            NodeState::Accepted { repo, .. } => Some(repo),
            _ => None,
        }),
    ) {
        policy.ensure_disjoint(repo)?;
        if journal.root.starts_with(repo.canonicalize()?) {
            return Err(invalid("publication metadata is candidate-owned"));
        }
    }
    let state_path = journal.root.join("state.json");
    if read(&state_path, 64 * 1024 * 1024)? != serde_json::to_vec_pretty(state)? {
        return Err(invalid("saved native state differs from completed state"));
    }
    if !matches!(&state.final_state, NodeState::Accepted {run_log,..} if run_log.as_os_str() == journal.root.join("final.stdout").as_os_str())
    {
        return Err(invalid("final evidence is not the native fixed stdout"));
    }
    candidate::common(&state.current_repo).await?;
    candidate::validate_checkpoints(state).await?;
    let source = SourceIdentity {
        repo: wire_path(&state.current_repo.canonicalize()?)?,
        commit: state.current_commit.clone(),
        tree: candidate::git(&state.current_repo, &["rev-parse", "HEAD^{tree}"]).await?,
    };
    if !hex(&source.commit, 40) || !hex(&source.tree, 40) {
        return Err(invalid("publication requires SHA-1 Git identities"));
    }
    Ok(source)
}

fn read_prepared(
    plan: &Plan,
    journal: &Journal,
    state: &WorkflowState,
    source: &SourceIdentity,
) -> Result<Prepared> {
    let path = journal.root.join("publication-request.json");
    let bytes = read(&path, 64 * 1024)?;
    let request = decode(&bytes)?;
    let root = wire_path(&journal.root)?;
    let policy = plan.publication.as_ref().unwrap();
    let mut accepted = state.clone();
    accepted.accepted = true;
    let expected = pin_bytes(
        root.join("state.json"),
        &serde_json::to_vec_pretty(&accepted)?,
    );
    if request.source.repo.as_os_str() != source.repo.as_os_str()
        || request.source.commit != source.commit
        || request.source.tree != source.tree
        || request.target != policy.target
        || request.ref_name != policy.ref_name
        || request.native_state != expected
        || request.native_state.path.as_os_str() != expected.path.as_os_str()
    {
        return Err(invalid("immutable publication request binding changed"));
    }
    for (pin, filename) in [
        (&request.native_final_stdout, "final.stdout"),
        (&request.native_final_stderr, "final.stderr"),
    ] {
        if pin.path.as_os_str() != root.join(filename).as_os_str() || &file_pin(&pin.path)? != pin {
            return Err(invalid("original final stream pin changed"));
        }
    }
    let token = request
        .attempt_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| invalid("attempt JobId missing"))?;
    let attempt: JobId = token
        .parse()
        .map_err(|_| invalid("attempt JobId invalid"))?;
    if token != attempt.to_string()
        || request.attempt_dir.as_os_str()
            != root.join("publication-attempt").join(token).as_os_str()
        || request.readback_path.as_os_str()
            != request.attempt_dir.join("readback.json").as_os_str()
    {
        return Err(invalid(
            "request attempt/readback is not the exact native reservation",
        ));
    }
    check(&request.attempt_dir, true)?;
    Ok(Prepared {
        fingerprint: digest(&bytes),
        request,
        bytes,
        path,
        attempt,
    })
}

fn decode(bytes: &[u8]) -> Result<Request> {
    if bytes.len() > 64 * 1024 {
        return Err(invalid("publication request exceeds 64 KiB"));
    }
    let value: serde_json::Value = serde_json::from_slice(bytes)?;
    for key in [
        "",
        "/source",
        "/native_state",
        "/native_final_stdout",
        "/native_final_stderr",
    ] {
        if !value.pointer(key).is_some_and(serde_json::Value::is_object) {
            return Err(invalid("request boundaries require JSON objects"));
        }
    }
    // Decode ORIGINAL bytes: the shape prepass must not collapse duplicate keys.
    let request: Request = serde_json::from_slice(bytes)?;
    if request.schema_version != 1
        || !hex(&request.source.commit, 40)
        || !hex(&request.source.tree, 40)
    {
        return Err(invalid("invalid request schema/source"));
    }
    for path in [
        &request.source.repo,
        &request.attempt_dir,
        &request.readback_path,
    ] {
        ordinary(path)?;
    }
    for pin in [
        &request.native_state,
        &request.native_final_stdout,
        &request.native_final_stderr,
    ] {
        ordinary(&pin.path)?;
        if !hex(&pin.sha256, 64) || pin.byte_len > 512 * 1024 * 1024 {
            return Err(invalid("invalid request file pin"));
        }
    }
    Ok(request)
}

// Convert only native-owned OS local-drive paths ONCE. Never repair wire input.
fn wire_path(path: &Path) -> Result<PathBuf> {
    let text = path
        .to_str()
        .ok_or_else(|| invalid("non-UTF8 native path"))?;
    let wire = PathBuf::from(text.strip_prefix("\\\\?\\").unwrap_or(text));
    ordinary(&wire)?;
    Ok(wire)
}
fn ordinary(path: &Path) -> Result<()> {
    let text = path.to_str().ok_or_else(|| invalid("non-UTF8 wire path"))?;
    let bytes = text.as_bytes();
    if bytes.len() < 3
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1] != b':'
        || !matches!(bytes[2], b'/' | b'\\')
        || !path.is_absolute()
    {
        return Err(invalid(
            "only ordinary absolute local-drive paths supported",
        ));
    }
    for part in text[3..].split(['/', '\\']) {
        let base = part.split('.').next().unwrap_or("").to_uppercase();
        let reserved = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"].iter().any(|p| {
                base.strip_prefix(p).is_some_and(|n| {
                    matches!(
                        n,
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                    )
                })
            });
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with([' ', '.'])
            || reserved
            || part.chars().any(|c| c < ' ' || ":<>\"|?*".contains(c))
        {
            return Err(invalid("unsafe or ambiguous local-drive path"));
        }
    }
    Ok(())
}
fn check(path: &Path, directory: bool) -> Result<()> {
    for ancestor in path.ancestors() {
        let metadata = fs::symlink_metadata(ancestor)?;
        #[cfg(windows)]
        let reparse = {
            use std::os::windows::fs::MetadataExt;
            metadata.file_attributes() & 0x400 != 0
        };
        #[cfg(not(windows))]
        let reparse = false;
        if reparse
            || metadata.file_type().is_symlink()
            || (if ancestor == path {
                if directory {
                    !metadata.is_dir()
                } else {
                    !metadata.is_file()
                }
            } else {
                !metadata.is_dir()
            })
        {
            return Err(invalid(
                "publication path must be regular and non-redirected",
            ));
        }
    }
    Ok(())
}
pub(super) fn read(path: &Path, cap: u64) -> Result<Vec<u8>> {
    check(path, false)?;
    let mut bytes = Vec::new();
    File::open(path)?.take(cap + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > cap {
        return Err(invalid("publication file exceeds byte cap"));
    }
    Ok(bytes)
}
pub(super) fn file_pin(path: &Path) -> Result<FilePin> {
    check(path, false)?;
    let mut file = File::open(path)?.take(512 * 1024 * 1024 + 1);
    let mut hash = Sha256::new();
    let mut byte_len = 0;
    let mut buffer = [0; 65536];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        byte_len += count as u64;
        if byte_len > 512 * 1024 * 1024 {
            return Err(invalid("publication evidence exceeds byte cap"));
        }
        hash.update(&buffer[..count]);
    }
    Ok(FilePin {
        path: path.into(),
        sha256: format!("{:x}", hash.finalize()),
        byte_len,
    })
}
fn empty_attempt(path: &Path) -> Result<()> {
    check(path, true)?;
    if fs::read_dir(path)?.next().is_some() {
        return Err(invalid("never-dispatched attempt is not empty"));
    }
    Ok(())
}
fn present(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn pin_bytes(path: PathBuf, bytes: &[u8]) -> FilePin {
    FilePin {
        path,
        sha256: digest(bytes),
        byte_len: bytes.len() as u64,
    }
}
fn hex(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn invalid(message: &str) -> Error {
    Error::Validation(message.into())
}

#[cfg(test)]
#[path = "publication_prepare_tests.rs"]
mod publication_prepare_tests;
