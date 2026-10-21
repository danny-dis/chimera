//! Static native projection, not authenticated REA Evidence or engine qualification.
//! Checks envelope identity, request binding, profile shape, and concrete result fields.
//! Does not recompute RFC 8785 profile/Evidence semantic digests or authenticate nested
//! native API/value-flow semantics. The controller bounds and retains the raw bytes.
//! Explicit null native API/value-flow facts are retained as upstream unknowns.
use super::native::{NativeOperation, NativeQuery};
#[path = "native_shape.rs"]
mod shape;
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use serde_json::Value;
use shape::normalized;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct NativeReport {
    pub schema: String,
    pub evidence_id: String,
    pub artifact_sha256: String,
    pub provider: Value,
    pub analysis_profile: Value,
    pub operation: String,
    pub confidence: String,
    pub authority: String,
    pub parameters: Value,
    pub normalized_result: Value,
    pub limitations: Vec<String>,
    pub locations: Value,
    pub evidence_links: Value,
    pub environment: Value,
    pub raw_sha256: String,
    pub runtime_verified: bool,
    pub reconstruction_authorized: bool,
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("missing string {key}"))
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn evidence_id(v: &Value) -> bool {
    v.as_str()
        .and_then(|s| s.strip_prefix("ev_"))
        .is_some_and(digest)
}
fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    v.get(key)
        .and_then(Value::as_array)
        .with_context(|| format!("missing array {key}"))
}
fn strings(v: &Value, key: &str) -> Result<Vec<String>> {
    array(v, key)?
        .iter()
        .map(|x| {
            x.as_str()
                .map(str::to_owned)
                .context("non-string array item")
        })
        .collect()
}
fn nullable_text(v: &Value, key: &str) -> Result<()> {
    ensure!(
        v.get(key).is_some_and(|x| x.is_null() || x.is_string()),
        "invalid {key}"
    );
    Ok(())
}
fn bools(v: &Value, keys: &[&str]) -> Result<()> {
    for key in keys {
        ensure!(
            v.get(*key).is_some_and(Value::is_boolean),
            "missing bool {key}"
        );
    }
    Ok(())
}
fn count(v: &Value, key: &str) -> Result<()> {
    ensure!(
        v.get(key).and_then(Value::as_u64).is_some(),
        "invalid count {key}"
    );
    Ok(())
}
fn records(v: &Value, key: &str, fields: &[&str]) -> Result<()> {
    for item in array(v, key)? {
        ensure!(item.is_object(), "invalid {key} record");
        for field in fields {
            text(item, field)?;
        }
    }
    Ok(())
}

fn envelope_metadata(v: &Value) -> Result<()> {
    for location in array(v, "locations")? {
        match text(location, "kind")? {
            "address" => {
                ensure!(!text(location, "address")?.is_empty(), "empty address");
            }
            "address-range" => {
                text(location, "start")?;
                text(location, "end")?;
            }
            "artifact-path" => {
                ensure!(!text(location, "path")?.is_empty(), "empty artifact path");
            }
            "file-offset" => count(location, "offset")?,
            "file-offset-range" => {
                count(location, "start")?;
                count(location, "end")?;
            }
            _ => anyhow::bail!("invalid evidence location"),
        }
    }
    ensure!(
        array(v, "evidence_links")?.iter().all(evidence_id),
        "invalid evidence links"
    );
    let environment = v.get("environment").context("missing environment")?;
    if !environment.is_null() {
        for key in ["id", "platform", "architecture"] {
            ensure!(
                !text(environment, key)?.is_empty(),
                "empty environment field"
            );
        }
        ensure!(
            matches!(
                text(environment, "isolation")?,
                "none" | "process" | "container" | "virtual-machine"
            ),
            "invalid environment isolation"
        );
    }
    Ok(())
}

/// Bind a pinned static observation to admitted request and current file bytes.
/// Digest fields are syntax-checked only; raw_sha256 commits to the received bytes,
/// not the truth of provider claims. No runtime or reconstruction authority follows.
pub fn summarize_native(
    bytes: &[u8],
    target: &Path,
    query: &NativeQuery,
    expected_sha256: &str,
) -> Result<NativeReport> {
    query.validate()?;
    ensure!(digest(expected_sha256), "invalid expected artifact digest");
    let crate::observation_json::StrictValue(v) =
        serde_json::from_slice(bytes).context("invalid native evidence JSON")?;
    let object = v.as_object().context("native evidence must be an object")?;
    const FIELDS: &[&str] = &[
        "evidence_id",
        "subject",
        "provider",
        "analysis_profile",
        "predicate_type",
        "operation",
        "parameters",
        "raw_result",
        "normalized_result",
        "confidence",
        "authority",
        "environment",
        "limitations",
        "locations",
        "evidence_links",
    ];
    ensure!(
        object.len() == FIELDS.len() && FIELDS.iter().all(|k| object.contains_key(*k)),
        "invalid evidence envelope fields"
    );
    ensure!(
        text(&v, "operation")? == query.operation.operation(),
        "native operation mismatch"
    );
    let overview = query.operation == NativeOperation::Overview;
    ensure!(
        text(&v, "predicate_type")? == "rea.analysis"
            && text(&v, "confidence")? == if overview { "derived" } else { "observed" }
            && text(&v, "authority")? == "shipped-artifact",
        "invalid native observation authority/predicate"
    );
    ensure!(evidence_id(&v["evidence_id"]), "invalid evidence ID");
    let provider = &v["provider"];
    ensure!(
        if overview {
            text(provider, "id")? == "rea-workflow"
                && text(provider, "name")? == "REA composed investigation workflow"
                && text(provider, "version")? == "1"
        } else {
            text(provider, "id")? == "ghidra"
                && text(provider, "name")? == "Ghidra"
                && text(provider, "version")? == "12.1.4"
        },
        "unexpected native provider"
    );
    let profile = &v["analysis_profile"];
    ensure!(
        profile.is_object()
            && profile["provider"] == *provider
            && profile["parameters"].is_object()
            && digest(text(profile, "digest")?),
        "invalid analysis profile identity/shape"
    );
    if overview {
        let upstream = &profile["parameters"]["upstream_analysis_profile"];
        ensure!(
            profile["parameters"]["workflow_revision"] == 2
                && text(&upstream["provider"], "id")? == "ghidra"
                && text(&upstream["provider"], "name")? == "Ghidra"
                && text(&upstream["provider"], "version")? == "12.1.4"
                && upstream["parameters"].is_object()
                && digest(text(upstream, "digest")?),
            "native overview upstream profile/revision mismatch"
        );
    }
    let mut parameters = v["parameters"].clone();
    if matches!(&query.operation, NativeOperation::Instructions)
        && parameters.get("document") == Some(&Value::Null)
    {
        parameters
            .as_object_mut()
            .context("parameters must be an object")?
            .remove("document");
    }
    ensure!(
        parameters == query.parameters(),
        "native parameters mismatch"
    );
    let subject = &v["subject"];
    ensure!(
        !text(subject, "name")?.is_empty() && text(subject, "format")? == "pe",
        "invalid native subject"
    );
    ensure!(
        subject.get("architecture").is_some_and(|x| x.is_null()
            || x.as_str()
                .is_some_and(|s| matches!(s, "x86" | "x86_64" | "arm" | "arm64" | "mips"))),
        "invalid subject architecture"
    );
    ensure!(
        subject.pointer("/digest/sha256").and_then(Value::as_str) == Some(expected_sha256),
        "subject digest mismatch"
    );
    let canonical = target.canonicalize().context("native target unavailable")?;
    ensure!(
        canonical.is_file()
            && Path::new(text(subject, "local_path")?)
                .canonicalize()
                .context("subject path unavailable")?
                == canonical,
        "native target path mismatch"
    );
    ensure!(
        crate::workflows::file_hash(&canonical, 64 * 1024 * 1024)? == expected_sha256,
        "native target bytes mismatch"
    );
    envelope_metadata(&v)?;
    normalized(&v["normalized_result"], &query.operation)?;
    if query.operation == NativeOperation::ReadBytes {
        ensure!(
            v["normalized_result"]["requested_bytes"].as_u64() == query.length.map(u64::from),
            "native byte result requested length mismatch"
        );
    }
    let mut limitations = strings(&v, "limitations")?;
    if matches!(
        query.operation,
        NativeOperation::Function | NativeOperation::Instructions
    ) {
        limitations.extend(strings(&v["normalized_result"], "limitations")?);
    }
    Ok(NativeReport {
        schema: "ghost-ree-native-report-v1".into(),
        evidence_id: text(&v, "evidence_id")?.into(),
        artifact_sha256: expected_sha256.into(),
        provider: provider.clone(),
        analysis_profile: profile.clone(),
        operation: query.operation.operation().into(),
        confidence: text(&v, "confidence")?.into(),
        authority: text(&v, "authority")?.into(),
        parameters: v["parameters"].clone(),
        normalized_result: v["normalized_result"].clone(),
        limitations,
        locations: v["locations"].clone(),
        evidence_links: v["evidence_links"].clone(),
        environment: v["environment"].clone(),
        raw_sha256: crate::evidence::sha256(bytes),
        runtime_verified: false,
        reconstruction_authorized: false,
    })
}
