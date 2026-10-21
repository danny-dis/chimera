//! Approved static evidence -> existing Factory markdown spec. No builder is executed.
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub struct HandoffInput {
    pub operator_approved: bool,
    pub approved_obligations_sha256: String,
    pub source_root: PathBuf,
    pub protected_root: PathBuf,
    pub obligations: PathBuf,
    pub evidence: PathBuf,
    pub output_dir: PathBuf,
    pub max_files: usize,
    pub max_source_bytes: u64,
}
#[derive(Debug, Serialize)]
pub struct Handoff {
    pub spec_path: PathBuf,
    pub manifest_path: PathBuf,
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn ordinary(path: &Path) -> Result<()> {
    ensure!(path.is_absolute(), "absolute handoff paths required");
    for parent in path.ancestors() {
        let m = fs::symlink_metadata(parent)?;
        ensure!(!m.file_type().is_symlink(), "symlink ancestor rejected");
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            ensure!(
                m.file_attributes() & 0x400 == 0,
                "reparse ancestor rejected"
            );
        }
        ensure!(m.is_file() || m.is_dir(), "special files rejected");
    }
    Ok(())
}
fn directory(path: &Path) -> Result<PathBuf> {
    ordinary(path)?;
    ensure!(path.is_dir(), "directory required");
    Ok(fs::canonicalize(path)?)
}
fn read(path: &Path, max: u64) -> Result<Vec<u8>> {
    ordinary(path)?;
    let m = fs::metadata(path)?;
    ensure!(
        m.is_file() && m.len() <= max,
        "regular bounded file required"
    );
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(max + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= max, "file grew beyond quota");
    Ok(bytes)
}
fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("missing string {key}"))
}
fn disjoint(a: &Path, b: &Path) -> bool {
    !a.starts_with(b) && !b.starts_with(a)
}
fn uncertainty_marker(v: &Value) -> bool {
    ["state", "status"].iter().any(|key| matches!(v.get(key).and_then(Value::as_str), Some("unknown" | "unavailable" | "inconclusive")))
        || v.get("confidence").and_then(Value::as_str) == Some("inferred")
}
fn uncertain(v: &Value) -> bool {
    match v {
        Value::Null=>true,
        Value::String(s)=>matches!(s.as_str(),"unknown"|"unavailable"|"inconclusive"|"inferred"),
        Value::Array(a)=>a.iter().any(uncertain),
        Value::Object(o)=>o.iter().any(|(k,v)| {
            (matches!(k.as_str(),"state"|"status") && matches!(v.as_str(),Some("unknown"|"unavailable"|"inconclusive"))) ||
            (k=="confidence" && v=="inferred") ||
            // Null optional graph fields are not facts and don't invalidate adjacent observations.
            (v.is_object() || v.is_array()) && uncertain(v)
        }),
        _=>false,
    }
}

/// A selected value cannot shed uncertainty carried by its governing objects.
pub(crate) fn validate_obligation_selection<'a>(evidence: &'a Value, pointer: &str) -> Result<&'a Value> {
    ensure!(pointer.starts_with("/normalized_result/"), "obligations must select normalized evidence");
    let mut selected = evidence;
    for token in pointer.split('/').skip(1) {
        ensure!(!uncertainty_marker(selected), "uncertain governing evidence cannot become an observed obligation");
        selected = selected.pointer(&format!("/{token}")).context("evidence pointer missing")?;
    }
    ensure!(!uncertainty_marker(selected) && !uncertain(selected), "unknown, unavailable or inferred evidence is not an observed obligation");
    Ok(selected)
}
pub fn export_handoff(input: &HandoffInput) -> Result<Handoff> {
    ensure!(
        input.operator_approved,
        "explicit operator approval required"
    );
    ensure!(
        digest(&input.approved_obligations_sha256),
        "invalid approved obligation pin"
    );
    let source = directory(&input.source_root)?;
    let protected = directory(&input.protected_root)?;
    ensure!(
        disjoint(&source, &protected),
        "source and protected roots must be disjoint"
    );
    let obligation_bytes = read(&input.obligations, 1048576)?;
    ensure!(
        hash(&obligation_bytes) == input.approved_obligations_sha256,
        "approved obligations changed"
    );
    let evidence_bytes = read(&input.evidence, 67108864)?;
    let obligation_path = fs::canonicalize(&input.obligations)?;
    let evidence_path = fs::canonicalize(&input.evidence)?;
    ensure!(
        obligation_path.starts_with(&protected) && evidence_path.starts_with(&protected),
        "evidence and approvals must be protected from builder mutation"
    );
    let obligations: Value = serde_json::from_slice(&obligation_bytes)?;
    let evidence: Value = serde_json::from_slice(&evidence_bytes)?;
    let report = crate::summarize(&evidence_bytes, &source)?;
    ensure!(
        text(&obligations, "schema")? == "ghost-ree-obligations-v1",
        "wrong obligation schema"
    );
    ensure!(
        !text(&obligations, "approved_by")?.trim().is_empty(),
        "approving operator required"
    );
    ensure!(
        obligations["evidence_id"] == report.evidence_id,
        "wrong evidence identity"
    );
    ensure!(
        obligations["evidence_sha256"] == hash(&evidence_bytes),
        "wrong evidence file digest"
    );
    ensure!(
        obligations["artifact_sha256"] == evidence["normalized_result"]["root_artifact_sha256"],
        "wrong artifact digest"
    );
    let source_sha256 =
        crate::reconstruction::source_digest(&source, input.max_files, input.max_source_bytes)?;
    ensure!(
        obligations["source_sha256"] == source_sha256,
        "source changed since approval"
    );
    let items = obligations["obligations"]
        .as_array()
        .context("obligations must be an array")?;
    ensure!(
        !items.is_empty() && items.len() <= 256,
        "bounded nonempty obligations required"
    );
    let mut ids = BTreeSet::new();
    let mut selected_items = Vec::new();
    let mut spec=String::from("# Spec: Evidence-backed reconstruction\n\n## Goal\nImplement the explicitly approved static obligations below in the candidate repository.\n\n## Context\n");
    spec.push_str(&format!("- Evidence ID: {}\n- Evidence SHA-256: {}\n- Original source SHA-256: {}\n- Static evidence is not proof of general runtime equivalence.\n\n## Acceptance Criteria\n",report.evidence_id,hash(&evidence_bytes),source_sha256));
    for item in items {
        let id = text(item, "id")?;
        ensure!(
            !id.is_empty()
                && id.len() <= 128
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                && ids.insert(id),
            "invalid or duplicate obligation ID"
        );
        let statement = text(item, "statement")?;
        ensure!(
            !statement.trim().is_empty()
                && statement.len() <= 4096
                && !statement.chars().any(char::is_control),
            "bounded single-line statement required"
        );
        let pointer = text(item, "evidence_pointer")?;
        let selected = validate_obligation_selection(&evidence, pointer)?;
        let value_hash = hash(&serde_json::to_vec(selected)?);
        ensure!(
            text(item, "evidence_value_sha256")? == value_hash,
            "selected evidence value changed"
        );
        spec.push_str(&format!("- [ ] {id}: {statement}\n"));
        selected_items.push(json!({"id":id,"statement":statement,"evidence_pointer":pointer,"evidence_value_sha256":value_hash}));
    }
    spec.push_str("\n## Out of Scope\n- Do not change the original, approvals, evidence, protected scenarios or evaluator.\n- Do not claim general equivalence or self-approve reconstruction.\n- Run independent protected comparison after the builder finishes.\n");
    ensure!(spec.len() <= 1048576, "spec quota exceeded");
    ensure!(input.output_dir.is_absolute(), "absolute output required");
    let parent = directory(input.output_dir.parent().context("output parent missing")?)?;
    let output = parent.join(
        input
            .output_dir
            .file_name()
            .context("output name missing")?,
    );
    ensure!(
        disjoint(&output, &source) && disjoint(&output, &protected),
        "handoff output overlaps source/protected roots"
    );
    ensure!(!output.try_exists()?, "handoff output must be fresh");
    fs::create_dir(&output)?;
    let receipt = Handoff {
        spec_path: output.join("spec.md"),
        manifest_path: output.join("manifest.json"),
    };
    let mut manifest = json!({"schema":"ghost-ree-handoff-v1","state":"started","builder_executed":false,
        "approved_obligations_sha256":input.approved_obligations_sha256,"evidence_id":report.evidence_id,
        "evidence_sha256":hash(&evidence_bytes),"source_sha256":source_sha256,"spec_sha256":hash(spec.as_bytes()),"obligations":selected_items,
        "limitations":["Operator-approved static obligations, not general reconstruction or hostile-code confinement.","Protected evaluation must run outside builder mutation scope."]});
    crate::scope::atomic_write(
        &output,
        "manifest.json",
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    let result: Result<()> = (|| {
        crate::scope::atomic_write(&output, "spec.md", spec.as_bytes())?;
        ensure!(
            hash(&read(&input.obligations, 1048576)?) == input.approved_obligations_sha256,
            "approval changed during export"
        );
        ensure!(
            hash(&read(&input.evidence, 67108864)?) == hash(&evidence_bytes),
            "evidence changed during export"
        );
        ensure!(
            crate::reconstruction::source_digest(&source, input.max_files, input.max_source_bytes)?
                == source_sha256,
            "source changed during export"
        );
        Ok(())
    })();
    manifest["state"] = json!(if result.is_ok() { "ready" } else { "failed" });
    if let Err(error) = &result {
        manifest["error"] = json!(format!("{error:#}"));
    }
    crate::scope::atomic_write(
        &output,
        "manifest.json",
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    result?;
    Ok(receipt)
}
