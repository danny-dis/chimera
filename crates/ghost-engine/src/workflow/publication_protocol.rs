//! Pure validation of pinned trusted-helper claims, not publication authority.
//! The caller admits the predetermined regular readback file and supplies its
//! bytes; this module performs no I/O and establishes no live remote truth.
use super::publication_ledger::FilePin;
use ghost_core::error::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceIdentity {
    pub(super) repo: PathBuf,
    pub(super) commit: String,
    pub(super) tree: String,
}

pub(super) struct Expected {
    pub(super) source: SourceIdentity,
    pub(super) target: String,
    pub(super) ref_name: String,
    pub(super) readback_path: PathBuf,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PublishedIdentity {
    pub(super) commit: String,
    pub(super) tree: String,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Evidence {
    pub(super) source: SourceIdentity,
    pub(super) target: String,
    pub(super) ref_name: String,
    pub(super) published: PublishedIdentity,
    pub(super) api_actor_id: u64,
    pub(super) git_actor_id: u64,
    pub(super) source_only: bool,
    pub(super) source_unchanged: bool,
    pub(super) controls_unchanged: bool,
    pub(super) identity_preserved: bool,
    pub(super) defaults_preserved: bool,
    pub(super) owned_cleanup: bool,
    pub(super) remote_verified: bool,
}

#[derive(Debug)]
pub(super) struct AcceptedEvidence {
    pub(super) evidence: Evidence,
    pub(super) readback: FilePin,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultWire {
    schema_version: u32,
    passed: bool,
    unknown_effect: bool,
    evidence: Evidence,
    readback: FilePin,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadbackWire {
    schema_version: u32,
    passed: bool,
    unknown_effect: bool,
    evidence: Evidence,
}

pub(super) fn verify(
    stdout: &[u8],
    readback: &[u8],
    expected: &Expected,
) -> Result<AcceptedEvidence> {
    if stdout.len() > 64 * 1024 || readback.len() > 1024 * 1024 {
        return Err(invalid("publication result or readback exceeds byte cap"));
    }
    validate_expected(expected)?;
    validate_object_shapes(stdout, true)?;
    validate_object_shapes(readback, false)?;
    // Decode the original bytes: Value's last-key-wins maps cannot reject duplicates.
    let result: ResultWire = serde_json::from_slice(stdout)?;
    let artifact: ReadbackWire = serde_json::from_slice(readback)?;
    if result.schema_version != 1
        || !result.passed
        || result.unknown_effect
        || artifact.schema_version != 1
        || !artifact.passed
        || artifact.unknown_effect
    {
        return Err(invalid(
            "publication result/readback does not attest success",
        ));
    }
    let pin = &result.readback;
    if !pin.path.is_absolute()
        || pin.path.as_os_str() != expected.readback_path.as_os_str()
        || !hex(&pin.sha256, 64)
        || pin.byte_len != readback.len() as u64
        || pin.sha256 != format!("{:x}", Sha256::digest(readback))
    {
        return Err(invalid(
            "publication readback path, length or SHA-256 mismatch",
        ));
    }
    validate_evidence(&result.evidence, expected)?;
    if result.evidence != artifact.evidence
        || result.evidence.source.repo.as_os_str() != artifact.evidence.source.repo.as_os_str()
    {
        return Err(invalid("publication result and readback evidence differ"));
    }
    Ok(AcceptedEvidence {
        evidence: result.evidence,
        readback: result.readback,
    })
}

fn validate_object_shapes(bytes: &[u8], has_pin: bool) -> Result<()> {
    let document: serde_json::Value = serde_json::from_slice(bytes)?;
    for path in ["", "/evidence", "/evidence/source", "/evidence/published"] {
        if !document
            .pointer(path)
            .is_some_and(serde_json::Value::is_object)
        {
            return Err(invalid("publication wire boundaries must be JSON objects"));
        }
    }
    if has_pin
        && !document
            .get("readback")
            .is_some_and(serde_json::Value::is_object)
    {
        return Err(invalid("publication readback pin must be a JSON object"));
    }
    Ok(())
}

fn validate_expected(expected: &Expected) -> Result<()> {
    if !expected.source.repo.is_absolute()
        || !expected.readback_path.is_absolute()
        || !hex(&expected.source.commit, 40)
        || !hex(&expected.source.tree, 40)
    {
        return Err(invalid(
            "publication expectations require absolute paths and source hashes",
        ));
    }
    let repo = expected.target.strip_prefix("zoey-bots/").unwrap_or("");
    if repo.is_empty()
        || repo.len() > 100
        || matches!(repo, "." | "..")
        || !repo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(invalid(
            "publication target must be zoey-bots/<safe repository name>",
        ));
    }
    let branch = expected.ref_name.strip_prefix("refs/heads/").unwrap_or("");
    if branch.is_empty()
        || expected.ref_name.len() > 255
        || branch.contains("..")
        || !branch
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b))
        || branch.split('/').any(|part| {
            part.is_empty()
                || part.starts_with('.')
                || part.ends_with('.')
                || part.ends_with(".lock")
        })
    {
        return Err(invalid(
            "publication ref must be refs/heads/<safe branch name>",
        ));
    }
    Ok(())
}

fn validate_evidence(evidence: &Evidence, expected: &Expected) -> Result<()> {
    if evidence.source.repo.as_os_str() != expected.source.repo.as_os_str()
        || evidence.source.commit != expected.source.commit
        || evidence.source.tree != expected.source.tree
        || evidence.target != expected.target
        || evidence.ref_name != expected.ref_name
        || !hex(&evidence.published.commit, 40)
        || !hex(&evidence.published.tree, 40)
        || evidence.published.tree != expected.source.tree
        || evidence.api_actor_id != 292583889
        || evidence.git_actor_id != 292583889
    {
        return Err(invalid(
            "publication source, destination, published tree or actor mismatch",
        ));
    }
    if !evidence.source_only
        || !evidence.source_unchanged
        || !evidence.controls_unchanged
        || !evidence.identity_preserved
        || !evidence.defaults_preserved
        || !evidence.owned_cleanup
        || !evidence.remote_verified
    {
        return Err(invalid(
            "publication requires all trusted mechanical helper claims",
        ));
    }
    Ok(())
}

fn hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn invalid(message: &str) -> Error {
    Error::Configuration(message.into())
}
