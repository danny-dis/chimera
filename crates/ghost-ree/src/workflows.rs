//! Execution-free workflows over hash-verified Factory evidence.
use crate::{
    factory::verify_investigation,
    provider::{capture, command, node_script_path},
    scope::{atomic_write, output_path, validate_config},
    Config,
};
use anyhow::{ensure, Context, Result};
use ghost_core::ids::JobId;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Workflow {
    TraceFeature,
    TraceSemantics,
    CompareVersions,
    CompareExportShapes,
    View,
}
impl Workflow {
    pub fn command(self) -> &'static str {
        match self {
            Self::TraceFeature => "trace-application-feature",
            Self::TraceSemantics => "trace-javascript-semantics",
            Self::CompareVersions => "compare-application-versions",
            Self::CompareExportShapes => "compare-javascript-export-shapes",
            Self::View => "inspect-analysis-view",
        }
    }
    fn operation(self) -> String {
        self.command().replace('-', "_")
    }
    fn inputs(self) -> usize {
        if matches!(self, Self::CompareVersions | Self::CompareExportShapes) {
            2
        } else {
            1
        }
    }
}

/// Conservative admitted argument surface; REA remains the schema authority.
pub fn prepare_workflow(kind: Workflow, query: &Value, inputs: usize) -> Result<()> {
    ensure!(inputs == kind.inputs(), "wrong number of verified inputs");
    ensure!(
        serde_json::to_vec(query)?.len() <= 65536,
        "query exceeds 64 KiB"
    );
    let keys: &[&str] = match kind {
        Workflow::TraceFeature => &["seed", "direction"],
        Workflow::TraceSemantics => &["query"],
        Workflow::CompareVersions => &[],
        Workflow::CompareExportShapes => &[
            "left_module_path",
            "left_export_name",
            "right_module_path",
            "right_export_name",
        ],
        Workflow::View => &["view"],
    };
    strict_keys(query, keys)?;
    match kind {
        Workflow::TraceFeature => {
            let seed = &query["seed"];
            strict_keys(seed, &["kind", "value", "match", "case_sensitive"])?;
            ensure!(
                matches!(
                    seed["kind"].as_str(),
                    Some(
                        "node-id"
                            | "route"
                            | "string"
                            | "api"
                            | "channel"
                            | "module"
                            | "native-export"
                    )
                ),
                "unsupported literal seed"
            );
            let value = seed["value"]
                .as_str()
                .context("literal string seed required")?;
            ensure!(
                value.len() <= 4096
                    && (!value.is_empty()
                        || (seed["match"] == "exact" && seed["kind"] != "node-id")),
                "bounded literal or explicit exact empty seed required"
            );
            ensure!(seed.get("match").is_none_or(|v|v.is_null() || matches!(v.as_str(),Some("exact"|"contains"))),"invalid match mode");
            ensure!(
                seed.get("case_sensitive").is_none_or(Value::is_boolean),
                "case_sensitive must be boolean"
            );
            ensure!(
                matches!(
                    query["direction"].as_str(),
                    Some("outgoing" | "incoming" | "both")
                ),
                "explicit upstream direction required"
            );
        }
        Workflow::TraceSemantics => {
            let q = &query["query"];
            strict_keys(
                q,
                &[
                    "seed",
                    "direction",
                    "allowed_relations",
                    "include_ambiguous_dynamic_edges",
                    "expected",
                ],
            )?;
            ensure!(
                matches!(
                    q["direction"].as_str(),
                    Some("backward-provenance" | "forward-influence" | "callers" | "ownership")
                ),
                "explicit upstream semantic direction required"
            );
            let seed = &q["seed"];
            let (field, prefix) = match seed["kind"].as_str() {
                Some("literal") => ("value", None),
                Some("semantic-node") => ("node_id", Some("jsrg_node_")),
                Some("application-node") => ("node_id", Some("jag_node_")),
                Some("function") => ("fingerprint_sha256", Some("")),
                Some("property" | "event") => ("name", None),
                Some("endpoint") => ("value", None),
                Some("boundary-field") => ("field", None),
                _ => anyhow::bail!("unsupported semantic seed"),
            };
            strict_keys(seed, &["kind", field])?;
            normalize_semantic_seed(seed)?;
            let value = seed.get(field).context("missing semantic seed value")?;
            if seed["kind"] == "literal" {
                ensure!(
                    value.is_null()
                        || value.is_number()
                        || value.is_boolean()
                        || value.as_str().is_some_and(|s| s.len() <= 4096),
                    "literal must be a bounded scalar"
                );
            } else {
                let s = value.as_str().context("string semantic seed required")?;
                ensure!(
                    !s.is_empty() && s.len() <= 4096,
                    "bounded semantic seed required"
                );
                if let Some(prefix) = prefix {
                    ensure!(prefixed_digest(s, prefix), "invalid semantic seed identity");
                }
            }
            ensure!(
                q.get("include_ambiguous_dynamic_edges")
                    .is_none_or(Value::is_boolean),
                "ambiguity flag must be boolean"
            );
            if let Some(relations) = q.get("allowed_relations") {
                let a = relations.as_array().context("relations must be an array")?;
                ensure!(
                    !a.is_empty()
                        && a.iter()
                            .all(|v| v.as_str().is_some_and(|s| SEMANTIC_RELATIONS.contains(&s))),
                    "unsupported relation filter"
                );
            }
            if let Some(expected) = q.get("expected").filter(|v| !v.is_null()) {
                strict_keys(expected, &["role", "classes"])?;
                ensure!(
                    matches!(expected["role"].as_str(), Some("source" | "sink")),
                    "invalid expected role"
                );
                let classes = expected["classes"]
                    .as_array()
                    .context("classes must be an array")?;
                ensure!(
                    !classes.is_empty()
                        && classes
                            .iter()
                            .all(|v| v.as_str().is_some_and(|s| SEMANTIC_CLASSES.contains(&s))),
                    "invalid expected classes"
                );
            }
        }
        Workflow::CompareExportShapes => {
            for key in keys {
                ensure!(
                    query[*key]
                        .as_str()
                        .is_some_and(|s| !s.is_empty() && s.len() <= 4096),
                    "exact bounded export selector required: {key}"
                );
            }
        }
        Workflow::View => {
            let v = &query["view"];
            match v["kind"].as_str() {
                Some("summary") => strict_keys(v, &["kind"])?,
                Some("page") => {
                    strict_keys(v, &["kind", "collection", "offset", "limit"])?;
                    ensure!(
                        v["collection"] == "modules"
                            && v["offset"].as_u64().is_some()
                            && v["limit"].as_u64().is_some_and(|n| (1..=32).contains(&n)),
                        "bounded module page required"
                    );
                }
                Some("item") => {
                    strict_keys(v, &["kind", "collection", "selector"])?;
                    ensure!(v["collection"] == "modules", "only module items admitted");
                    let s = &v["selector"];
                    if s.get("path").is_some() {
                        strict_keys(s, &["path"])?;
                        ensure!(
                            s["path"].as_str().is_some_and(|s| s.len() <= 4096),
                            "exact bounded module path required"
                        );
                    } else {
                        strict_keys(s, &["node_id"])?;
                        ensure!(
                            s["node_id"]
                                .as_str()
                                .is_some_and(|s| prefixed_digest(s, "jag_node_")),
                            "exact module node ID required"
                        );
                    }
                }
                _ => anyhow::bail!("unsupported view"),
            }
        }
        Workflow::CompareVersions => {}
    }
    Ok(())
}
// Compare numeric literals as JavaScript Numbers without rewriting dispatch or evidence.
fn normalize_semantic_seed(seed: &Value) -> Result<Value> {
    let mut normalized = seed.clone();
    if seed["kind"] == "literal" {
        if let Some(number) = seed["value"].as_number() {
            let value = number.as_f64().context("finite numeric literal required")?;
            ensure!(value.is_finite(), "finite numeric literal required");
            if let Some(integer) = number.as_i64() {
                ensure!(
                    value as i128 == integer as i128,
                    "integer literal loses precision as a JavaScript Number"
                );
            } else if let Some(integer) = number.as_u64() {
                ensure!(
                    value as i128 == integer as i128,
                    "integer literal loses precision as a JavaScript Number"
                );
            }
            normalized["value"] = serde_json::Number::from_f64(value)
                .context("finite numeric literal required")?
                .into();
        }
    }
    Ok(normalized)
}

fn prefixed_digest(s: &str, prefix: &str) -> bool {
    s.strip_prefix(prefix).is_some_and(|v| {
        v.len() == 64
            && v.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}
fn strict_keys(value: &Value, keys: &[&str]) -> Result<()> {
    let object = value
        .as_object()
        .context("query component must be an object")?;
    ensure!(
        object.keys().all(|k| keys.contains(&k.as_str())),
        "unknown or evidence-replacing query option"
    );
    Ok(())
}
const SEMANTIC_CLASSES: &[&str] = &[
    "module",
    "function",
    "parameter",
    "binding",
    "expression",
    "literal",
    "property-slot",
    "call-site",
    "return-site",
    "closure-capture",
    "promise",
    "task",
    "event",
    "listener",
    "timer",
    "child-process",
    "stdio",
    "signal",
    "config-source",
    "request",
    "response",
    "boundary",
    "resource",
    "unknown-frontier",
];
const SEMANTIC_RELATIONS: &[&str] = &[
    "acquires",
    "aggregates",
    "aliases",
    "argument-to-parameter",
    "awaits",
    "calls",
    "cancels-timer",
    "captures",
    "chains",
    "coerces",
    "connects-stdio",
    "consumed-by",
    "constructs-request",
    "creates-promise",
    "defaults",
    "defines",
    "destructures",
    "detaches-task",
    "dispatches-candidate",
    "forwards-signal",
    "listens-error",
    "listens-exit",
    "owns",
    "overrides",
    "parses",
    "reads",
    "reads-argv",
    "reads-config",
    "reads-environment",
    "reads-property",
    "registers-listener",
    "releases",
    "removes-listener",
    "returns-task",
    "returns-to-call",
    "schedules-timer",
    "spawns",
    "spreads",
    "supplies-argv",
    "supplies-env",
    "supplies-request-field",
    "validates",
    "writes",
    "writes-property",
];

/// Selected typed-envelope validation. Full graph semantics/digests remain REA-owned.
pub fn validate_derived_file(
    path: &Path,
    kind: Workflow,
    parents: &[String],
    max_bytes: u64,
) -> Result<Value> {
    ensure!(
        parents.len() == kind.inputs(),
        "wrong number of parent evidence identities"
    );
    let predicates = match kind {
        Workflow::TraceFeature => "rea.application-feature-trace",
        Workflow::TraceSemantics => "rea.javascript-semantic-trace",
        Workflow::CompareVersions => "rea.application-version-comparison",
        Workflow::CompareExportShapes => "rea.javascript-export-shape-comparison",
        Workflow::View => "rea.analysis-view",
    };
    let before = file_hash(path, max_bytes)?;
    let value = crate::derived::validate(path, &kind.operation(), predicates, parents, max_bytes)?;
    ensure!(
        file_hash(path, max_bytes)? == before,
        "derived evidence changed during validation"
    );
    let n = &value["normalized_result"];
    match kind {
        Workflow::TraceFeature => {
            ensure!(
                n["source_evidence_id"] == parents[0]
                    && n["trace_id"]
                        .as_str()
                        .is_some_and(|s| prefixed_digest(s, "jatr_"))
                    && n["coverage"].is_object()
                    && n["summary"].is_object(),
                "incomplete or wrong-parent feature trace"
            );
        }
        Workflow::TraceSemantics => {
            ensure!(n["coverage"].is_object(), "semantic coverage missing");
            if let Some(id) = n.get("source_evidence_id") {
                ensure!(id == &parents[0], "wrong semantic parent");
            }
        }
        Workflow::View => ensure!(
            n["parent_evidence_id"] == parents[0] && n["coverage"].is_object(),
            "incomplete or wrong-parent view"
        ),
        Workflow::CompareVersions | Workflow::CompareExportShapes => {
            ensure!(
                n["left"]["evidence_id"] == parents[0]
                    && n["right"]["evidence_id"] == parents[1]
                    && n["coverage"].is_object(),
                "comparison parent identity or coverage missing"
            );
        }
    }
    Ok(value)
}

/// Validate a selected response against a caller-admitted workflow request.
pub fn validate_derived_file_for_query(
    path: &Path,
    kind: Workflow,
    parents: &[String],
    query: &Value,
    max_bytes: u64,
) -> Result<Value> {
    prepare_workflow(kind, query, parents.len())?;
    ensure!(
        parents.iter().all(|p| prefixed_digest(p, "ev_")),
        "invalid parent identity"
    );
    ensure!(
        parents.len() != 2 || parents[0] != parents[1],
        "comparison inputs must be distinct"
    );
    let value = validate_derived_file(path, kind, parents, max_bytes)?;
    let n = &value["normalized_result"];
    // These defaults/echoes belong to the pinned REA input schemas and services.
    // They bind selected metadata to the admitted request, not full graph semantics.
    let expected_parameters = match kind {
        Workflow::TraceFeature => {
            let mut seed = query["seed"].clone();
            let object = seed.as_object_mut().context("seed object required")?;
            object.entry("match").or_insert(Value::Null);
            object.entry("case_sensitive").or_insert(json!(false));
            ensure!(
                n["seed"] == seed && n["direction"] == query["direction"],
                "feature result does not answer the admitted seed/direction"
            );
            json!({"application_evidence_id":parents[0], "native_evidence_ids":[], "seed":seed, "direction":query["direction"]})
        }
        Workflow::TraceSemantics => {
            let mut semantic = query["query"].clone();
            let object = semantic
                .as_object_mut()
                .context("semantic query object required")?;
            object
                .entry("include_ambiguous_dynamic_edges")
                .or_insert(json!(false));
            object.entry("expected").or_insert(Value::Null);
            semantic["seed"] = normalize_semantic_seed(&semantic["seed"])?;
            ensure!(
                normalize_semantic_seed(&n["seed"])? == semantic["seed"]
                    && n["direction"] == semantic["direction"],
                "semantic result does not answer the admitted seed/direction"
            );
            json!({"application_evidence_id":parents[0], "query":semantic})
        }
        Workflow::CompareVersions => {
            json!({"left_evidence_id":parents[0], "right_evidence_id":parents[1], "left_native_evidence_ids":[], "right_native_evidence_ids":[]})
        }
        Workflow::CompareExportShapes => {
            let mut parameters = query.clone();
            parameters["left_evidence_id"] = json!(parents[0]);
            parameters["right_evidence_id"] = json!(parents[1]);
            for side in ["left", "right"] {
                ensure!(
                    n[side]["requested_module_path"] == query[format!("{side}_module_path")]
                        && n[side]["requested_export_name"] == query[format!("{side}_export_name")],
                    "export result does not answer the admitted {side} selectors"
                );
            }
            parameters
        }
        Workflow::View => {
            ensure!(
                n["view"] == query["view"],
                "result is not the admitted view"
            );
            json!({"parent_evidence_id":parents[0], "view":query["view"]})
        }
    };
    let mut selected_parameters = value["parameters"].clone();
    if matches!(kind, Workflow::TraceSemantics) {
        if let Some(seed) = selected_parameters.pointer_mut("/query/seed") {
            *seed = normalize_semantic_seed(seed)?;
        }
    }
    ensure!(
        selected_parameters == expected_parameters,
        "provider parameters do not match the admitted request"
    );
    Ok(value)
}

pub struct WorkflowRequest {
    pub repo: PathBuf,
    pub investigations: Vec<JobId>,
    pub workflow: Workflow,
    pub query: Value,
    pub output: PathBuf,
    pub trusted_local: bool,
}

pub(crate) fn file_hash(path: &Path, max: u64) -> Result<String> {
    let meta = std::fs::symlink_metadata(path)?;
    ensure!(
        meta.is_file() && !meta.file_type().is_symlink(),
        "regular evidence file required"
    );
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            meta.file_attributes() & 0x400 == 0,
            "reparse evidence unsupported"
        );
    }
    let mut reader = std::fs::File::open(path)?.take(max + 1);
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buf = [0u8; 65536];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        ensure!(bytes <= max, "file exceeds quota");
        hash.update(&buf[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

/// Full outputs remain out of line. This profile validates selected metadata and
/// request echoes, not full upstream semantic digests or behavioral equivalence.
pub async fn run_workflow(config: &Config, request: &WorkflowRequest) -> Result<Value> {
    validate_config(config)?;
    ensure!(
        request.trusted_local,
        "trusted-local authorization required"
    );
    prepare_workflow(
        request.workflow,
        &request.query,
        request.investigations.len(),
    )?;
    let mut parents = Vec::new();
    for id in &request.investigations {
        let r = verify_investigation(&request.repo, *id)?;
        ensure!(
            r.report.is_some() && r.evidence_id.is_some(),
            "completed inspection evidence required"
        );
        parents.push(r);
    }
    let output = output_path(
        &request.output,
        &std::fs::canonicalize(&parents[0].evidence_dir)?,
    )?;
    ensure!(
        parents.iter().all(|p| !output.starts_with(&p.evidence_dir)),
        "output cannot be inside parent evidence"
    );
    std::fs::create_dir(&output)?;
    let started = Instant::now();
    let mut manifest = json!({"schema":"ghost-ree-workflow-v1","state":"started","workflow":request.workflow,"runtime_verified":false,"config":config,"parent_investigations":request.investigations,"query":request.query,"trust_mode":"trusted-local-not-sandboxed"});
    atomic_write(
        &output,
        "manifest.json",
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    let result:Result<Value>=async {
        // Build full inline inputs on disk; do not materialize canonical parents in Rust.
        let mut input=std::fs::OpenOptions::new().write(true).create_new(true).open(output.join("input.json"))?;
        input.write_all(b"{")?;
        let mut parent_hashes=Vec::new();
        for (i,p) in parents.iter().enumerate() {
            let path=p.evidence_dir.join("analysis.stdout");
            let hash=file_hash(&path,64*1024*1024)?;
            ensure!(p.artifacts.iter().any(|a|a.name=="analysis.stdout" && a.sha256==hash),"parent evidence changed after read-back");
            let key=if matches!(request.workflow,Workflow::View){"source"}else if parents.len()==2 {if i==0{"left"}else{"right"}}else{"application"};
            if i>0 {input.write_all(b",")?;}
            write!(input,"{}:",serde_json::to_string(key)?)?;
            if matches!(request.workflow,Workflow::View){input.write_all(b"{\"kind\":\"inline\",\"evidence\":")?;}
            let copied=std::io::copy(&mut std::fs::File::open(&path)?.take(64*1024*1024+1),&mut input)?;
            ensure!(copied<=64*1024*1024,"parent grew beyond quota");
            if matches!(request.workflow,Workflow::View){input.write_all(b"}")?;}
            parent_hashes.push(hash);
        }
        for (key,value) in request.query.as_object().unwrap() {input.write_all(b",")?;write!(input,"{}:{}",serde_json::to_string(key)?,serde_json::to_string(value)?)?;}
        input.write_all(b"}")?; input.sync_all()?;drop(input);
        manifest["input_sha256"]=json!(file_hash(&output.join("input.json"),129*1024*1024)?);
        manifest["parent_sha256"]=json!(parent_hashes);
        manifest["dispatcher_sha256"]=json!(file_hash(&config.dispatcher,1024*1024)?);
        let launcher=node_script_path(&config.dispatcher)?;
        let version=capture(config,&output,"rea-version",&[launcher.clone(),"--version".into()]).await?;
        ensure!(std::str::from_utf8(&version)?.trim()==config.expected_version,"REA version mismatch");
        let mut cmd=command(config,&output)?;
        cmd.args([launcher,request.workflow.command().into(),output.join("input.json").to_string_lossy().into_owned(),"--json".into()]);
        let raw=ghost_process::output_to_files(&mut cmd,Duration::from_millis(config.deadline_ms),ghost_process::OutputLimits{stdout_bytes:config.stdout_bytes,stderr_bytes:config.stderr_bytes},&output.join("analysis.stdout"),&output.join("analysis.stderr")).await?;
        ensure!(raw.status.success(),"workflow failed; see retained diagnostics");
        // Bounded selected projection; canonical provider stdout stays unchanged.
        let parent_ids=parents.iter().map(|p|p.evidence_id.clone().unwrap()).collect::<Vec<_>>();
        let value=validate_derived_file_for_query(&output.join("analysis.stdout"),request.workflow,&parent_ids,&request.query,config.stdout_bytes as u64)?;
        let id=value["evidence_id"].as_str().context("workflow evidence ID missing")?;
        for (i,p) in parents.iter().enumerate() {
            let r=verify_investigation(&request.repo,request.investigations[i])?;
            ensure!(r.evidence_id==p.evidence_id && file_hash(&p.evidence_dir.join("analysis.stdout"),64*1024*1024)?==parent_hashes[i],"parent evidence changed during workflow");
        }
        ensure!(file_hash(&output.join("input.json"),129*1024*1024)?==manifest["input_sha256"].as_str().unwrap(),"workflow input mutated");
        let report=json!({"evidence_id":id,"operation":value["operation"],"parent_evidence_ids":parents.iter().map(|p|p.evidence_id.clone()).collect::<Vec<_>>(),"raw_sha256":file_hash(&output.join("analysis.stdout"),config.stdout_bytes as u64)?,"stdout_bytes":raw.stdout_bytes,"stderr_bytes":raw.stderr_bytes,"limitations":value["limitations"],"coverage":value["normalized_result"]["coverage"],"result_summary":value["normalized_result"]["summary"],"runtime_verified":false,"full_evidence":output.join("analysis.stdout")});
        ensure!(serde_json::to_vec(&report)?.len()<=65536,"derived report exceeds quota");
        atomic_write(&output,"report.json",&serde_json::to_vec_pretty(&report)?)?;
        Ok(report)
    }.await;
    manifest["elapsed_ms"] = json!(started.elapsed().as_millis());
    manifest["state"] = json!(if result.is_ok() { "complete" } else { "failed" });
    match &result {
        Ok(report) => manifest["report"] = report.clone(),
        Err(e) => manifest["error"] = json!(format!("{e:#}")),
    }
    atomic_write(
        &output,
        "manifest.json",
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    result
}
