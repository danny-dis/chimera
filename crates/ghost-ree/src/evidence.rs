use anyhow::{ensure, Context, Result};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct Report {
    pub evidence_id: String,
    pub artifact_sha256: String,
    pub provider: Value,
    pub coverage: Value,
    pub node_count: usize,
    pub edge_count: usize,
    pub module_count: usize,
    pub module_paths: Vec<String>,
    pub unknown_evidence_contexts: Option<usize>,
    pub limitations: Vec<String>,
    pub projection_limited: bool,
    pub runtime_verified: bool,
    pub raw_sha256: String,
}

pub(crate) fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn text<'a>(v: &'a Value, pointer: &str) -> Result<&'a str> {
    v.pointer(pointer)
        .and_then(Value::as_str)
        .context(format!("missing string {pointer}"))
}
fn same_path(a: &str, b: &Path) -> bool {
    Path::new(a) == b
        || matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

/// A bounded projection of selected pinned REA fields, not upstream schema authentication.
pub fn summarize(bytes: &[u8], target: &Path) -> Result<Report> {
    let v: Value = serde_json::from_slice(bytes).context("invalid provider JSON")?;
    ensure!(
        text(&v, "/operation")? == "analyze_javascript_application",
        "unexpected operation"
    );
    ensure!(
        text(&v, "/predicate_type")? == "rea.javascript-application-analysis",
        "unexpected predicate"
    );
    ensure!(
        text(&v, "/provider/id")? == "rea-javascript-application",
        "unexpected provider"
    );
    text(&v, "/provider/name")?;
    text(&v, "/provider/version")?;
    ensure!(
        v.get("analysis_profile").is_some() && v.get("raw_result").is_some(),
        "missing required profile/raw field"
    );
    ensure!(
        text(&v, "/authority")? == "shipped-artifact",
        "unexpected authority"
    );
    ensure!(
        matches!(
            text(&v, "/confidence")?,
            "observed" | "derived" | "inferred"
        ),
        "invalid confidence"
    );
    let id = text(&v, "/evidence_id")?;
    ensure!(
        id.strip_prefix("ev_").is_some_and(digest),
        "invalid evidence ID"
    );
    let n = &v["normalized_result"];
    let artifact = text(n, "/root_artifact_sha256")?;
    ensure!(
        digest(artifact) && text(&v, "/subject/digest/sha256")? == artifact,
        "invalid or inconsistent artifact digest"
    );
    ensure!(
        same_path(text(n, "/input_path")?, target)
            && same_path(text(&v, "/subject/local_path")?, target),
        "provider target mismatch"
    );
    ensure!(
        text(n, "/format")? == "directory" && text(&v, "/subject/format")? == "directory",
        "unsupported target format"
    );
    ensure!(
        n["integrity_contradictions"]
            .as_array()
            .context("missing integrity contradictions")?
            .is_empty(),
        "integrity contradiction"
    );
    let graph = &n["graph"];
    ensure!(
        text(graph, "/schema")? == "JavaScriptApplicationGraph",
        "unexpected graph schema"
    );
    let nodes = graph["nodes"].as_array().context("missing nodes")?;
    let edges = graph["edges"].as_array().context("missing edges")?;
    let coverage = &graph["coverage"];
    crate::coverage::validate_coverage(coverage)?;
    let status = text(coverage, "/status")?;
    ensure!(
        matches!(status, "complete" | "partial" | "unknown" | "unavailable"),
        "unknown coverage status"
    );
    let truncated = coverage["truncated"]
        .as_bool()
        .context("missing truncation flag")?;
    ensure!(
        coverage.get("omitted_count").is_some() && coverage["limits"].is_array(),
        "missing coverage metadata"
    );
    ensure!(
        status != "complete" || (!truncated && coverage["omitted_count"].as_u64() == Some(0)),
        "contradictory complete coverage"
    );
    let mut limitations = Vec::new();
    for list in [&v["limitations"], &n["limitations"]] {
        for item in list.as_array().context("missing limitations")? {
            let s = item.as_str().context("non-string limitation")?;
            if !limitations.iter().any(|x| x == s) {
                limitations.push(s.to_string());
            }
        }
    }
    let mut paths = Vec::new();

    for node in nodes {
        if node["kind"] == "javascript-module" {
            for observation in node["observations"]
                .as_array()
                .context("missing module observations")?
            {
                if observation
                    .pointer("/properties/semantic_role")
                    .and_then(Value::as_str)
                    != Some("source-module")
                {
                    continue;
                }
                if let Some(path) = observation
                    .pointer("/properties/path")
                    .and_then(Value::as_str)
                {
                    if !paths.iter().any(|x| x == path) {
                        paths.push(path.to_string());
                    }
                }
            }
        }
    }
    paths.sort();
    let module_count = paths.len();
    let mut projection_limited = paths.len() > 32 || limitations.len() > 64;
    paths.truncate(32);
    limitations.truncate(64);
    for s in paths.iter_mut().chain(limitations.iter_mut()) {
        if s.chars().count() > 512 {
            *s = s.chars().take(512).collect();
            projection_limited = true;
        }
    }
    let unknown_evidence_contexts = n
        .pointer("/semantic_graph/evidence_contexts")
        .and_then(Value::as_array)
        .map(|xs| {
            xs.iter()
                .filter(|x| x["state"] == "unknown" || x["state"] == "unavailable")
                .count()
        });
    let report = Report {
        evidence_id: id.into(),
        artifact_sha256: artifact.into(),
        provider: v["provider"].clone(),
        coverage: coverage.clone(),
        node_count: nodes.len(),
        edge_count: edges.len(),
        module_count,
        module_paths: paths,
        unknown_evidence_contexts,
        limitations,
        projection_limited,
        runtime_verified: false,
        raw_sha256: sha256(bytes),
    };
    ensure!(
        serde_json::to_vec(&report)?.len() <= 65536,
        "summary exceeds 64 KiB projection budget"
    );
    Ok(report)
}
