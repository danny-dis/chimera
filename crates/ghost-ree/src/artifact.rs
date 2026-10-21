//! Separately admitted, execution-free artifact operations. Not a reconstruction verdict.
use crate::evidence::sha256;
use anyhow::{ensure, Context, Result};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum ArtifactOperation {
    Inventory,
    ManagedArtifact,
    ManagedMembers,
    PeResources,
}
impl ArtifactOperation {
    pub fn operation(self) -> &'static str {
        match self {
            Self::Inventory => "inspect_artifact",
            Self::ManagedArtifact => "inspect_managed_artifact",
            Self::ManagedMembers => "inspect_managed_members",
            Self::PeResources => "inspect_pe_resources",
        }
    }
    pub(crate) fn command(self) -> &'static str {
        match self {
            Self::Inventory => "inspect-artifact",
            Self::ManagedArtifact => "inspect-managed-artifact",
            Self::ManagedMembers => "inspect-managed-members",
            Self::PeResources => "inspect-pe-resources",
        }
    }
    fn provider(self) -> &'static str {
        match self {
            Self::Inventory => "rea-artifact-graph",
            Self::ManagedArtifact | Self::ManagedMembers => "rea-dotnet-static",
            Self::PeResources => "rea-pe-resources",
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ArtifactReport {
    pub schema: &'static str,
    pub operation: String,
    pub evidence_id: String,
    pub artifact_sha256: String,
    pub format: String,
    pub provider: Value,
    pub coverage: Value,
    pub counts: Value,
    pub samples: Value,
    pub limitations: Vec<String>,
    pub projection_limited: bool,
    pub runtime_verified: bool,
    pub reconstruction_authorized: bool,
    pub raw_sha256: String,
}
fn text<'a>(value: &'a Value, pointer: &str) -> Result<&'a str> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .context(format!("missing string {pointer}"))
}
fn array<'a>(value: &'a Value, pointer: &str) -> Result<&'a Vec<Value>> {
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .context(format!("missing array {pointer}"))
}
fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn identifier(value: &str, prefix: &str) -> bool {
    value.strip_prefix(prefix).is_some_and(digest)
}
fn same_path(value: &str, target: &Path) -> bool {
    matches!(std::fs::canonicalize(value), Ok(path) if matches!(std::fs::canonicalize(target), Ok(t) if path == t))
}
fn parse(bytes: &[u8]) -> Result<Value> {
    // These four pinned static profiles admit duplicate-free, safe-integer JSON.
    // The public-probe parser's numeric restriction is deliberately retained.
    let value: crate::observation_json::StrictValue = serde_json::from_slice(bytes)?;
    Ok(value.0)
}
fn envelope(value: &Value, target: &Path, operation: ArtifactOperation) -> Result<()> {
    ensure!(
        text(value, "/operation")? == operation.operation(),
        "unexpected artifact operation"
    );
    ensure!(
        text(value, "/predicate_type")? == "rea.analysis",
        "unexpected artifact predicate"
    );
    ensure!(
        text(value, "/provider/id")? == operation.provider(),
        "unexpected artifact provider"
    );
    ensure!(
        text(value, "/provider/version")? == "1",
        "unexpected provider schema version"
    );
    text(value, "/provider/name")?;
    ensure!(
        text(value, "/authority")? == "shipped-artifact"
            && text(value, "/confidence")? == "observed",
        "unexpected artifact authority/confidence"
    );
    ensure!(
        value.get("analysis_profile") == Some(&Value::Null)
            && value.get("raw_result") == Some(&Value::Null),
        "unexpected profile/raw representation"
    );
    ensure!(
        identifier(text(value, "/evidence_id")?, "ev_"),
        "invalid evidence ID"
    );
    ensure!(
        same_path(text(value, "/subject/local_path")?, target),
        "provider target mismatch"
    );
    ensure!(
        digest(text(value, "/subject/digest/sha256")?),
        "invalid artifact digest"
    );
    Ok(())
}

/// Selected pinned schema checks, not full upstream Evidence authentication.
/// `None` is only valid for directory inventory; regular files require Ghost's own digest.
pub fn summarize_artifact(
    bytes: &[u8],
    target: &Path,
    operation: ArtifactOperation,
    input_sha256: Option<&str>,
) -> Result<ArtifactReport> {
    let value = parse(bytes)?;
    envelope(&value, target, operation)?;
    let root_hash = text(&value, "/subject/digest/sha256")?;
    ensure!(
        input_sha256.is_some() || (target.is_dir() && operation == ArtifactOperation::Inventory),
        "file evidence requires independently inventoried input digest"
    );
    if let Some(expected) = input_sha256 {
        ensure!(
            digest(expected) && expected == root_hash,
            "provider artifact digest does not match input bytes"
        );
    }
    let format = text(&value, "/subject/format")?;
    let result = &value["normalized_result"];
    ensure!(result.is_object(), "missing artifact result");
    let (counts, samples) = match operation {
        ArtifactOperation::Inventory => inventory_projection(&value, target)?,
        ArtifactOperation::ManagedArtifact | ArtifactOperation::ManagedMembers => {
            managed_projection(&value, target, operation)?
        }
        ArtifactOperation::PeResources => resources_projection(&value, target)?,
    };
    let mut limited = false;
    let mut limitations = Vec::new();
    for list in [&value["limitations"], &result["limitations"]] {
        for item in list.as_array().context("missing limitations")? {
            let item = item.as_str().context("non-string limitation")?;
            if limitations.len() < 64 {
                let short: String = item.chars().take(512).collect();
                limited |= short != item;
                if !limitations.contains(&short) {
                    limitations.push(short);
                }
            } else {
                limited = true;
            }
        }
    }
    Ok(ArtifactReport {
        schema: "ghost-ree-artifact-report-v1",
        operation: operation.operation().into(),
        evidence_id: text(&value, "/evidence_id")?.into(),
        artifact_sha256: root_hash.into(),
        format: format.into(),
        provider: bounded(&value["provider"], &mut limited),
        coverage: bounded(&result["coverage"], &mut limited),
        counts,
        samples: bounded(&samples, &mut limited),
        limitations,
        projection_limited: limited,
        runtime_verified: false,
        reconstruction_authorized: false,
        raw_sha256: sha256(bytes),
    })
}
fn bounded(value: &Value, limited: &mut bool) -> Value {
    match value {
        Value::String(s) => {
            let short: String = s.chars().take(512).collect();
            *limited |= short != *s;
            json!(short)
        }
        Value::Array(items) => {
            *limited |= items.len() > 32;
            Value::Array(items.iter().take(32).map(|v| bounded(v, limited)).collect())
        }
        Value::Object(items) => {
            *limited |= items.len() > 64;
            Value::Object(
                items
                    .iter()
                    .take(64)
                    .map(|(k, v)| (k.clone(), bounded(v, limited)))
                    .collect(),
            )
        }
        other => other.clone(),
    }
}
fn artifact_identity(value: &Value, target: &Path) -> Result<()> {
    let result = &value["normalized_result"];
    ensure!(
        same_path(text(result, "/artifact/path")?, target),
        "result artifact path mismatch"
    );
    ensure!(
        text(result, "/artifact/sha256")? == text(value, "/subject/digest/sha256")?,
        "result digest mismatch"
    );
    ensure!(
        text(value, "/subject/format")? == "pe",
        "PE operation requires PE subject format"
    );
    Ok(())
}
fn managed_projection(
    value: &Value,
    target: &Path,
    operation: ArtifactOperation,
) -> Result<(Value, Value)> {
    artifact_identity(value, target)?;
    let result = &value["normalized_result"];
    ensure!(
        text(result, "/artifact/format")? == "pe",
        "managed result format mismatch"
    );
    ensure!(
        result
            .pointer("/artifact/byte_length")
            .and_then(Value::as_u64)
            == Some(std::fs::metadata(target)?.len()),
        "managed byte length mismatch"
    );
    ensure!(
        value["parameters"] == json!({}),
        "unexpected managed parameters"
    );
    let state = text(result, "/coverage/state")?;
    ensure!(
        matches!(state, "complete" | "partial" | "unavailable"),
        "invalid managed coverage"
    );
    let issues = array(result, "/coverage/issues")?;
    ensure!(
        state != "complete" || issues.is_empty(),
        "complete managed result has unresolved issues"
    );
    if operation == ArtifactOperation::ManagedArtifact {
        let classification = text(result, "/classification/status")?;
        ensure!(
            matches!(classification, "managed" | "not-managed" | "malformed"),
            "invalid managed classification"
        );
        ensure!(
            classification == "managed" || state != "complete",
            "unavailable managed metadata cannot be complete"
        );
        let references = array(result, "/references")?;
        let resources = array(result, "/resources")?;
        return Ok((
            json!({"references":references.len(),"resources":resources.len()}),
            json!({"classification":result["classification"],"assembly":result["assembly"],"module":result["module"],"references":references}),
        ));
    }
    ensure!(
        result.get("module").is_some(),
        "missing managed module identity"
    );
    let metadata_state = text(result, "/metadata/status")?;
    ensure!(
        matches!(
            metadata_state,
            "absent" | "complete" | "partial" | "malformed"
        ),
        "invalid metadata status"
    );
    ensure!(
        state != "complete" || metadata_state == "complete",
        "complete coverage requires complete metadata"
    );
    if state == "complete" {
        let mvid = text(result, "/module/mvid")?;
        ensure!(
            mvid.len() == 36
                && mvid.bytes().enumerate().all(|(i, b)| {
                    if [8, 13, 18, 23].contains(&i) {
                        b == b'-'
                    } else {
                        b.is_ascii_hexdigit()
                    }
                }),
            "complete members require a valid module MVID"
        );
    }
    ensure!(
        text(result, "/identity_scope/token_identity")? == "build-local",
        "unbound member token scope"
    );
    ensure!(
        text(result, "/identity_scope/requires_artifact_sha256")?
            == text(value, "/subject/digest/sha256")?,
        "member identity digest mismatch"
    );
    ensure!(
        result.pointer("/identity_scope/requires_mvid").is_some()
            && result["identity_scope"]["requires_mvid"] == result["module"]["mvid"],
        "member MVID mismatch"
    );
    let mut counts = json!({});
    for field in [
        "types",
        "fields",
        "methods",
        "member_refs",
        "call_edges",
        "field_accesses",
    ] {
        counts[field] = json!(array(result, &format!("/{field}"))?.len());
    }
    let names = |field: &str, name: &str| -> Result<Vec<Value>> {
        array(result, &format!("/{field}"))?
            .iter()
            .map(|v| Ok(json!(text(v, name)?)))
            .collect()
    };
    Ok((
        counts,
        json!({"types":names("types", "/full_name")?,"methods":names("methods", "/name")?,"fields":names("fields", "/name")?}),
    ))
}

fn inventory_projection(value: &Value, target: &Path) -> Result<(Value, Value)> {
    ensure!(
        value["parameters"] == json!({"integrity_policy":"fail"}),
        "unexpected inventory parameters"
    );
    let result = &value["normalized_result"];
    let subject = &result["subject"];
    ensure!(
        text(subject, "/root_sha256")? == text(value, "/subject/digest/sha256")?
            && text(subject, "/root_format")? == text(value, "/subject/format")?,
        "inventory root identity mismatch"
    );
    ensure!(
        identifier(text(subject, "/manifest_id")?, "agm_")
            && identifier(text(subject, "/root_artifact_id")?, "art_"),
        "invalid inventory identity"
    );
    let steps = array(result, "/substeps")?;
    ensure!(steps.len() == 1, "expected one inventory substep");
    let step = &steps[0];
    ensure!(
        step["operation"] == "inventory_artifact" && step["status"] == "completed",
        "invalid inventory substep"
    );
    let nested = &step["evidence"];
    ensure!(
        nested["operation"] == "inventory_artifact"
            && nested["predicate_type"] == "rea.analysis"
            && nested["provider"] == value["provider"]
            && nested["subject"] == value["subject"]
            && nested["parameters"] == value["parameters"]
            && nested["authority"] == "shipped-artifact"
            && nested["confidence"] == "observed",
        "nested inventory envelope mismatch"
    );
    ensure!(
        nested["evidence_id"] == step["evidence_id"]
            && identifier(text(nested, "/evidence_id")?, "ev_")
            && array(value, "/evidence_links")?.contains(&step["evidence_id"]),
        "nested inventory evidence binding mismatch"
    );
    let inventory = &nested["normalized_result"];
    let manifest = &inventory["manifest"];
    for field in [
        "manifest_id",
        "root_artifact_id",
        "root_sha256",
        "root_format",
    ] {
        ensure!(
            manifest[field] == subject[field],
            "nested inventory root mismatch"
        );
    }
    ensure!(
        array(result, "/contradictions")?.is_empty()
            && array(inventory, "/integrity_contradictions")?.is_empty(),
        "integrity contradiction"
    );
    let mut counts = json!({});
    for (field, count) in [
        ("nodes", "node_count"),
        ("occurrences", "occurrence_count"),
        ("edges", "edge_count"),
    ] {
        let items = array(inventory, &format!("/{field}"))?;
        ensure!(
            manifest[count].as_u64() == Some(items.len() as u64),
            "inventory manifest count mismatch"
        );
        counts[field] = json!(items.len());
    }
    let nodes = array(inventory, "/nodes")?;
    let roots: Vec<_> = nodes
        .iter()
        .filter(|n| n["artifact_id"] == subject["root_artifact_id"])
        .collect();
    ensure!(
        roots.len() == 1
            && roots[0]["sha256"] == subject["root_sha256"]
            && roots[0]["format"] == subject["root_format"],
        "missing or contradictory inventory root node"
    );
    if target.is_file() {
        ensure!(
            roots[0]["size"].as_u64() == Some(std::fs::metadata(target)?.len()),
            "inventory root size mismatch"
        );
    }
    let coverage = &result["coverage"];
    let status = text(coverage, "/status")?;
    ensure!(
        matches!(status, "complete-within-substeps" | "partial" | "truncated")
            && coverage["substeps_completed"].as_u64() == Some(1),
        "invalid inventory coverage"
    );
    for field in [
        "observations",
        "hypotheses",
        "unexplored_branches",
        "next_probes",
    ] {
        let items = array(result, &format!("/{field}"))?;
        let retained = coverage[format!("{field}_retained")]
            .as_u64()
            .context("missing retained count")?;
        let omitted = coverage[format!("{field}_omitted")]
            .as_u64()
            .context("missing omitted count")?;
        ensure!(
            retained == items.len() as u64
                && (status != "complete-within-substeps" || omitted == 0),
            "contradictory inventory coverage"
        );
        counts[field] = json!(items.len());
    }
    Ok((
        counts,
        json!({
            "paths":array(inventory,"/occurrences")?.iter().map(|v|text(v,"/logical_path").map(|s|json!(s))).collect::<Result<Vec<_>>>()?,
            "formats":nodes.iter().map(|v|text(v,"/format").map(|s|json!(s))).collect::<Result<Vec<_>>>()?,
            "next_operations":array(result,"/next_probes")?.iter().map(|v|text(v,"/operation").map(|s|json!(s))).collect::<Result<Vec<_>>>()?,
            "hypotheses":result["hypotheses"], "unexplored_branches":result["unexplored_branches"]
        }),
    ))
}
fn resources_projection(value: &Value, target: &Path) -> Result<(Value, Value)> {
    artifact_identity(value, target)?;
    let result = &value["normalized_result"];
    let length = std::fs::metadata(target)?.len();
    ensure!(
        result["artifact"]["bytes"].as_u64() == Some(length),
        "resource byte length mismatch"
    );
    ensure!(
        matches!(text(result, "/format")?, "pe32" | "pe32-plus"),
        "unexpected resource format"
    );
    let params = &value["parameters"];
    ensure!(
        params.as_object().is_some_and(|p| p.len() == 3)
            && same_path(text(params, "/path")?, target),
        "unexpected resource parameters"
    );
    ensure!(
        params["max_file_bytes"]
            .as_u64()
            .is_some_and(|n| (64..=67108864).contains(&n))
            && params["max_entries"]
                .as_u64()
                .is_some_and(|n| (1..=4096).contains(&n)),
        "resource limits out of range"
    );
    let resources = array(result, "/resources")?;
    let directories = array(result, "/directories")?;
    let icons = array(result, "/icon_groups")?;
    ensure!(
        text(result, "/coverage/status")? == "complete"
            && result["coverage"]["resources"].as_u64() == Some(resources.len() as u64),
        "invalid resource coverage"
    );
    let budget = params["max_entries"]
        .as_u64()
        .context("missing entry budget")?;
    let examined = directories
        .iter()
        .try_fold(0_u64, |total, d| -> Result<u64> {
            let named = d["named_entries"].as_u64().context("invalid named count")?;
            let ids = d["id_entries"].as_u64().context("invalid ID count")?;
            let next = total
                .checked_add(named)
                .and_then(|v| v.checked_add(ids))
                .context("resource entry count overflow")?;
            ensure!(next <= budget, "resource entry budget exceeded");
            Ok(next)
        })?;
    ensure!(
        result["coverage"]["examined_entries"].as_u64() == Some(examined)
            && examined <= params["max_entries"].as_u64().unwrap_or(0),
        "resource entry count mismatch"
    );
    ensure!(
        !result["directory"].is_null() || (resources.is_empty() && directories.is_empty()),
        "absent resource directory has entries"
    );
    for (index, resource) in resources.iter().enumerate() {
        ensure!(
            resource["index"].as_u64() == Some(index as u64),
            "invalid resource index"
        );
        let offset = resource
            .pointer("/payload/location/offset")
            .and_then(Value::as_u64)
            .context("missing payload offset")?;
        let bytes = resource
            .pointer("/payload/location/bytes")
            .and_then(Value::as_u64)
            .context("missing payload length")?;
        ensure!(
            offset <= length
                && bytes <= length - offset
                && digest(text(resource, "/payload/sha256")?),
            "invalid payload range/hash"
        );
    }
    Ok((
        json!({"resources":resources.len(),"directories":directories.len(),"icon_groups":icons.len()}),
        json!({"resources":resources,"icon_groups":icons,"machine":result["machine"]}),
    ))
}

#[path = "artifact_run.rs"]
mod run;
pub(crate) use run::checked_path;
pub use run::inspect_artifact;
