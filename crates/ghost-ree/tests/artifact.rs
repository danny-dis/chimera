//! Synthetic controlled-dispatcher contracts, NOT real-provider qualification.
use clap::ValueEnum;
use ghost_ree::artifact::{inspect_artifact, summarize_artifact, ArtifactOperation};
use ghost_ree::{Config, Request};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn operations() -> [ArtifactOperation; 4] {
    [
        ArtifactOperation::Inventory,
        ArtifactOperation::ManagedArtifact,
        ArtifactOperation::ManagedMembers,
        ArtifactOperation::PeResources,
    ]
}

fn identity(operation: &ArtifactOperation) -> (&'static str, &'static str, &'static str) {
    match operation {
        ArtifactOperation::Inventory => {
            ("inspect_artifact", "inspect-artifact", "rea-artifact-graph")
        }
        ArtifactOperation::ManagedArtifact => (
            "inspect_managed_artifact",
            "inspect-managed-artifact",
            "rea-dotnet-static",
        ),
        ArtifactOperation::ManagedMembers => (
            "inspect_managed_members",
            "inspect-managed-members",
            "rea-dotnet-static",
        ),
        ArtifactOperation::PeResources => (
            "inspect_pe_resources",
            "inspect-pe-resources",
            "rea-pe-resources",
        ),
    }
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn evidence(target: &Path, operation: &ArtifactOperation, digest: &str) -> Value {
    let (op, _, provider) = identity(operation);
    let artifact = json!({"path":target,"sha256":digest,"byte_length":32,"format":"pe"});
    let parameters = match operation {
        ArtifactOperation::Inventory => json!({"integrity_policy":"fail"}),
        ArtifactOperation::PeResources => {
            json!({"path":target,"max_file_bytes":1048576,"max_entries":64})
        }
        _ => json!({}),
    };
    let mut value = json!({
        "evidence_id":format!("ev_{}", "a".repeat(64)), "operation":op,
        "predicate_type":"rea.analysis", "parameters":parameters,
        "provider":{"id":provider,"name":"Synthetic dispatcher","version":"1"},
        "subject":{"digest":{"sha256":digest},"local_path":target,"format":"pe"},
        "analysis_profile":null,"raw_result":null,"confidence":"observed",
        "authority":"shipped-artifact","limitations":["Synthetic test only; no runtime evidence."],
        "normalized_result":null
    });
    value["normalized_result"] = match operation {
        ArtifactOperation::Inventory => {
            let manifest = json!({
                "manifest_id":format!("agm_{}", "c".repeat(64)),
                "root_artifact_id":format!("art_{}", "d".repeat(64)),
                "root_sha256":digest,"root_format":"pe","graph_sha256":"e".repeat(64),
                "node_count":1,"occurrence_count":1,"edge_count":0
            });
            let mut nested = value.clone();
            nested["evidence_id"] = json!(format!("ev_{}", "b".repeat(64)));
            nested["operation"] = json!("inventory_artifact");
            nested["normalized_result"] = json!({
                "manifest":manifest,
                "nodes":[{"artifact_id":manifest["root_artifact_id"],"format":"pe","sha256":digest,
                    "size":32,"media_type":null,"architecture":null,"content_state":"materialized","limitations":[]}],
                "occurrences":[{"occurrence_id":format!("occ_{}", "f".repeat(64)),
                    "artifact_id":manifest["root_artifact_id"],"parent_occurrence_id":null,
                    "logical_path":".","entry_kind":"file","artifact_kind":"executable","artifact_format":"pe",
                    "declared_size":32,"compressed_size":null,"executable":false,"encrypted":false,
                    "hash_status":"verified","source_location":null,"limitations":[]}],
                "edges":[],"provenance":[],"integrity_contradictions":[],"limitations":["Synthetic nested inventory."]
            });
            json!({
                "inspection_id":format!("ai_{}", "a".repeat(64)),
                "subject":{"root_sha256":digest,"root_format":"pe",
                    "root_artifact_id":manifest["root_artifact_id"],"manifest_id":manifest["manifest_id"]},
                "substeps":[{"substep_id":format!("ais_{}", "a".repeat(64)),
                    "operation":"inventory_artifact","status":"completed","evidence_id":nested["evidence_id"],"evidence":nested}],
                "observations":[],"hypotheses":[],"contradictions":[],"unexplored_branches":[],"next_probes":[],
                "coverage":{"status":"complete-within-substeps","substeps_completed":1,
                    "observations_retained":0,"observations_omitted":0,"hypotheses_retained":0,"hypotheses_omitted":0,
                    "unexplored_branches_retained":0,"unexplored_branches_omitted":0,
                    "next_probes_retained":0,"next_probes_omitted":0},
                "evidence_links":[format!("ev_{}", "b".repeat(64))],"limitations":["Synthetic inventory only."]
            })
        }
        ArtifactOperation::ManagedArtifact => json!({
            "artifact":artifact,
            "pe":{"machine":332,"machine_hex":"0x014c","architecture":"x86","optional_header":"pe32",
                "section_count":1,"characteristics":0,"cli":null},
            "classification":{"status":"not-managed","container":"pe","runtime_family":"unknown",
                "implementation":"not-managed","managed_architecture":"unknown","evidence":[]},
            "metadata":{"status":"absent","version":null,"stream_names":[],"table_row_counts":{}},
            "module":null,"assembly":null,"target_frameworks":[],"references":[],"resources":[],"attributes":[],
            "coverage":{"state":"unavailable","issues":[]},"limitations":["Synthetic absent CLI metadata."]
        }),
        ArtifactOperation::ManagedMembers => json!({
            "artifact":artifact,"module":null,"metadata":{"status":"absent","version":null,"table_row_counts":{}},
            "identity_scope":{"token_identity":"build-local","requires_artifact_sha256":digest,"requires_mvid":null},
            "types":[],"fields":[],"methods":[],"member_refs":[],"call_edges":[],"field_accesses":[],
            "coverage":{"state":"unavailable","issues":[]},"limitations":["Synthetic absent members."]
        }),
        ArtifactOperation::PeResources => json!({
            "artifact":{"path":target,"sha256":digest,"bytes":32},
            "format":"pe32","machine":332,"directory":null,"directories":[],
            "resources":[],"icon_groups":[],
            "coverage":{"status":"complete","examined_entries":0,"resources":0},
            "limitations":["Synthetic empty resource table."]
        }),
    };
    value["evidence_links"] = if matches!(operation, ArtifactOperation::Inventory) {
        value["normalized_result"]["evidence_links"].clone()
    } else {
        json!([])
    };
    value
}

struct Fixture {
    root: TempDir,
    config: Config,
    request: Request,
    response: Value,
    marker: PathBuf,
}

impl Fixture {
    fn new(operation: &ArtifactOperation, mode: &str, directory: bool) -> Self {
        let root = tempfile::tempdir().unwrap();
        let target = root
            .path()
            .join(if directory { "target" } else { "synthetic.exe" });
        if directory {
            std::fs::create_dir(&target).unwrap();
            std::fs::write(target.join("payload.bin"), [0_u8; 32]).unwrap();
        } else {
            std::fs::write(&target, [0_u8; 32]).unwrap();
        }
        let target = std::fs::canonicalize(target).unwrap();
        // Directory digests are provider-scheme identities, not authenticated file hashes.
        let digest = if directory {
            "1".repeat(64)
        } else {
            hash(&[0_u8; 32])
        };
        let mut response = evidence(&target, operation, &digest);
        if directory && matches!(operation, ArtifactOperation::Inventory) {
            response["subject"]["format"] = json!("directory");
            response["normalized_result"]["subject"]["root_format"] = json!("directory");
            let nested = &mut response["normalized_result"]["substeps"][0]["evidence"];
            nested["subject"]["format"] = json!("directory");
            nested["normalized_result"]["manifest"]["root_format"] = json!("directory");
            nested["normalized_result"]["nodes"][0]["format"] = json!("directory");
            nested["normalized_result"]["nodes"][0]["content_state"] = json!("virtual");
            nested["normalized_result"]["occurrences"][0]["entry_kind"] = json!("directory");
            nested["normalized_result"]["occurrences"][0]["artifact_format"] = json!("directory");
        }
        let node = std::env::var_os("GHOST_REE_TEST_NODE")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let result = std::process::Command::new("node")
                    .args(["-p", "process.execPath"])
                    .output()
                    .unwrap();
                assert!(result.status.success());
                PathBuf::from(String::from_utf8(result.stdout).unwrap().trim())
            });
        let marker = root.path().join("dispatcher-invocations.jsonl");
        let config = Config {
            node,
            dispatcher: root.path().join("synthetic-rea.cjs"),
            expected_version: "6.4.0".into(),
            deadline_ms: 5000,
            stdout_bytes: 1048576,
            stderr_bytes: 65536,
            heap_mb: 128,
            max_files: 64,
            max_input_bytes: 1048576,
        };
        let request = Request {
            allowed_root: root.path().to_owned(),
            target,
            output: root.path().join("receipt"),
            trusted_local: true,
        };
        let f = Self {
            root,
            config,
            request,
            response,
            marker,
        };
        f.dispatcher(operation, mode);
        f
    }

    fn dispatcher(&self, operation: &ArtifactOperation, mode: &str) {
        let (_, cli, _) = identity(operation);
        let script = format!(
            r#"
const fs=require('node:fs');
const mode={mode:?}, expected={cli:?}, target={target}, marker={marker};
const args=process.argv.slice(2), response={response};
fs.appendFileSync(marker, JSON.stringify(args)+'\n');
for(const key of ['REE_TEST_SECRET','NODE_OPTIONS','NODE_PATH','REA_CONFIG','OPENAI_API_KEY']) {{
  if(process.env[key]) {{ console.error('forbidden inherited environment '+key); process.exit(19); }}
}}
if(args[0]==='--version') {{ console.log(mode==='wrong-version'?'0.0.0':'6.4.0'); }}
else if(args.includes('--help')) {{
  console.log(expected+' --json --integrity-policy --max-file-bytes --max-entries --max-heap-mb --analysis-timeout-ms --artifact-format');
}} else {{
  if(args[0]!==expected || !args[1] || (fs.statSync(args[1]).ino!==fs.statSync(target).ino || fs.statSync(args[1]).dev!==fs.statSync(target).dev)) {{
    console.error('unexpected operation or target'); process.exit(20);
  }}
  if(expected==='inspect-artifact' && args[args.indexOf('--integrity-policy')+1]!=='fail') process.exit(21);
  if(expected==='inspect-pe-resources' &&
     (args[args.indexOf('--max-file-bytes')+1]!=='1048576' || args[args.indexOf('--max-entries')+1]!=='64')) process.exit(22);
  if(mode==='deadline') {{ setTimeout(()=>console.log(JSON.stringify(response)),10000); }}
  else if(mode==='stdout-overflow') {{ process.stdout.write('x'.repeat(100000)); }}
  else if(mode==='stderr-overflow') {{ process.stderr.write('x'.repeat(100000)); console.log(JSON.stringify(response)); }}
  else if(mode==='malformed') {{ console.log('{{not-json'); }}
  else {{
    if(mode==='mutate-file') fs.appendFileSync(fs.statSync(target).isDirectory()?target+'/payload.bin':target,'changed');
    if(mode==='mutate-dir') fs.mkdirSync(target+'/new-empty');
    console.log(JSON.stringify(response)); console.error('Synthetic dispatcher only.');
    if(mode==='nonzero') process.exitCode=7;
  }}
}}
"#,
            target = json!(self.request.target),
            marker = json!(self.marker),
            response = self.response
        );
        std::fs::write(&self.config.dispatcher, script).unwrap();
    }

    fn receipt(&self) -> Value {
        serde_json::from_slice(&std::fs::read(self.request.output.join("manifest.json")).unwrap())
            .unwrap()
    }

    fn assert_prewrite_rejection(&self) {
        assert!(
            !self.request.output.exists(),
            "rejected admission wrote output"
        );
        assert!(
            !self.marker.exists(),
            "rejected admission spawned dispatcher"
        );
    }

    fn assert_failed(&self) {
        assert_eq!(self.receipt()["state"], "failed");
        assert!(
            !self.request.output.join("report.json").exists(),
            "failed evidence published report"
        );
    }
}

fn project(
    value: &Value,
    target: &Path,
    operation: ArtifactOperation,
    digest: Option<&str>,
) -> anyhow::Result<Value> {
    let report = summarize_artifact(&serde_json::to_vec(value)?, target, operation, digest)?;
    Ok(serde_json::to_value(report)?)
}

#[test]
fn operation_allowlist_is_closed_and_serde_roundtrips() {
    let variants = ArtifactOperation::value_variants();
    let names: Vec<_> = variants
        .iter()
        .map(|op| op.to_possible_value().unwrap().get_name().to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "inventory",
            "managed-artifact",
            "managed-members",
            "pe-resources"
        ]
    );
    for name in [
        "execute",
        "extract-artifact",
        "inspect-managed-native-boundaries",
        "javascript",
        "arbitrary",
    ] {
        assert!(
            ArtifactOperation::from_str(name, false).is_err(),
            "admitted {name}"
        );
    }
    for op in operations() {
        let encoded = serde_json::to_value(op).unwrap();
        let decoded: ArtifactOperation = serde_json::from_value(encoded.clone()).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), encoded);
    }
}

#[tokio::test]
async fn all_file_operations_retain_exact_raw_and_static_report() {
    for operation in operations() {
        let f = Fixture::new(&operation, "success", false);
        let before = std::fs::read(&f.request.target).unwrap();
        let expected_coverage = f.response["normalized_result"]["coverage"].clone();
        let (upstream, _, provider) = identity(&operation);
        let report = serde_json::to_value(
            inspect_artifact(&f.config, &f.request, operation)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(report["schema"], "ghost-ree-artifact-report-v1");
        assert_eq!(report["operation"], upstream);
        assert_eq!(report["artifact_sha256"], hash(&before));
        assert_eq!(report["format"], "pe");
        assert_eq!(report["provider"]["id"], provider);
        assert_eq!(report["coverage"], expected_coverage);
        assert_eq!(report["evidence_id"], f.response["evidence_id"]);
        assert!(report["counts"].is_object());
        assert!(report["samples"].is_object());
        assert!(report["limitations"]
            .as_array()
            .unwrap()
            .iter()
            .all(Value::is_string));
        assert!(report["projection_limited"].is_boolean());
        assert_eq!(report["runtime_verified"], false);
        assert_eq!(report["reconstruction_authorized"], false);
        let raw = std::fs::read(f.request.output.join("analysis.stdout")).unwrap();
        assert_eq!(report["raw_sha256"], hash(&raw));
        assert_eq!(serde_json::from_slice::<Value>(&raw).unwrap(), f.response);
        let persisted: Value =
            serde_json::from_slice(&std::fs::read(f.request.output.join("report.json")).unwrap())
                .unwrap();
        assert_eq!(persisted, report);
        assert_eq!(f.receipt()["state"], "complete");
        assert_eq!(std::fs::read(&f.request.target).unwrap(), before);
    }
}

#[tokio::test]
async fn inventory_accepts_directory_provider_scheme_digest_without_file_hash_claim() {
    let f = Fixture::new(&ArtifactOperation::Inventory, "success", true);
    let result = inspect_artifact(&f.config, &f.request, ArtifactOperation::Inventory)
        .await
        .unwrap();
    let report = serde_json::to_value(result).unwrap();
    assert_eq!(report["artifact_sha256"], "1".repeat(64));
    assert_eq!(report["format"], "directory");
    assert_eq!(report["runtime_verified"], false);
    assert_eq!(f.receipt()["state"], "complete");
}

#[tokio::test]
async fn every_operation_requires_trusted_scope_before_any_write_or_dispatch() {
    for operation in operations() {
        let mut f = Fixture::new(&operation, "success", false);
        f.request.trusted_local = false;
        assert!(inspect_artifact(&f.config, &f.request, operation)
            .await
            .is_err());
        f.assert_prewrite_rejection();
    }
    for operation in operations() {
        let mut f = Fixture::new(&operation, "success", false);
        let allowed = f.root.path().join("other-root");
        std::fs::create_dir(&allowed).unwrap();
        f.request.allowed_root = allowed;
        assert!(inspect_artifact(&f.config, &f.request, operation)
            .await
            .is_err());
        f.assert_prewrite_rejection();
    }
}

#[tokio::test]
async fn noninventory_directory_targets_are_rejected_prewrite() {
    for operation in [
        ArtifactOperation::ManagedArtifact,
        ArtifactOperation::ManagedMembers,
        ArtifactOperation::PeResources,
    ] {
        let f = Fixture::new(&operation, "success", true);
        assert!(inspect_artifact(&f.config, &f.request, operation)
            .await
            .is_err());
        f.assert_prewrite_rejection();
    }
}

#[tokio::test]
async fn invalid_limits_and_file_byte_quota_are_rejected_prewrite() {
    for field in [
        "deadline",
        "stdout",
        "stderr",
        "heap",
        "files",
        "bytes",
        "file-quota",
    ] {
        let mut f = Fixture::new(&ArtifactOperation::Inventory, "success", false);
        match field {
            "deadline" => f.config.deadline_ms = 0,
            "stdout" => f.config.stdout_bytes = 0,
            "stderr" => f.config.stderr_bytes = 0,
            "heap" => f.config.heap_mb = 1,
            "files" => f.config.max_files = 0,
            "bytes" => f.config.max_input_bytes = 0,
            _ => f.config.max_input_bytes = 31,
        }
        assert!(
            inspect_artifact(&f.config, &f.request, ArtifactOperation::Inventory)
                .await
                .is_err(),
            "{field}"
        );
        f.assert_prewrite_rejection();
    }
}

#[tokio::test]
async fn directory_entry_and_aggregate_byte_quotas_are_rejected_prewrite() {
    for byte_quota in [false, true] {
        let mut f = Fixture::new(&ArtifactOperation::Inventory, "success", true);
        std::fs::write(f.request.target.join("second.bin"), [0_u8; 32]).unwrap();
        if byte_quota {
            f.config.max_input_bytes = 63;
        } else {
            f.config.max_files = 2;
        }
        assert!(
            inspect_artifact(&f.config, &f.request, ArtifactOperation::Inventory)
                .await
                .is_err()
        );
        f.assert_prewrite_rejection();
    }
}

#[tokio::test]
async fn output_collisions_never_overwrite_existing_file_or_directory() {
    for directory in [false, true] {
        let mut f = Fixture::new(&ArtifactOperation::Inventory, "success", false);
        f.request.output = f.root.path().join("existing");
        let sentinel = if directory {
            std::fs::create_dir(&f.request.output).unwrap();
            f.request.output.join("keep")
        } else {
            f.request.output.clone()
        };
        std::fs::write(&sentinel, b"untouched").unwrap();
        assert!(
            inspect_artifact(&f.config, &f.request, ArtifactOperation::Inventory)
                .await
                .is_err()
        );
        assert_eq!(std::fs::read(sentinel).unwrap(), b"untouched");
        assert!(!f.marker.exists());
    }
    let mut f = Fixture::new(&ArtifactOperation::Inventory, "success", true);
    f.request.output = f.request.target.join("evidence");
    assert!(
        inspect_artifact(&f.config, &f.request, ArtifactOperation::Inventory)
            .await
            .is_err()
    );
    f.assert_prewrite_rejection();
}

#[tokio::test]
async fn persistent_source_file_and_empty_directory_mutations_cannot_publish_success() {
    for operation in operations() {
        let f = Fixture::new(&operation, "mutate-file", false);
        assert!(inspect_artifact(&f.config, &f.request, operation)
            .await
            .is_err());
        f.assert_failed();
    }
    for mode in ["mutate-file", "mutate-dir"] {
        let f = Fixture::new(&ArtifactOperation::Inventory, mode, true);
        assert!(
            inspect_artifact(&f.config, &f.request, ArtifactOperation::Inventory)
                .await
                .is_err(),
            "{mode}"
        );
        f.assert_failed();
    }
}

#[tokio::test]
async fn nonzero_malformed_wrong_version_deadline_and_both_stream_overflows_fail_closed() {
    for mode in [
        "nonzero",
        "malformed",
        "wrong-version",
        "deadline",
        "stdout-overflow",
        "stderr-overflow",
    ] {
        let mut f = Fixture::new(&ArtifactOperation::PeResources, mode, false);
        if mode == "deadline" {
            f.config.deadline_ms = 1000;
        }
        if mode == "stdout-overflow" {
            f.config.stdout_bytes = 4096;
        }
        if mode == "stderr-overflow" {
            f.config.stderr_bytes = 4096;
        }
        assert!(
            inspect_artifact(&f.config, &f.request, ArtifactOperation::PeResources)
                .await
                .is_err(),
            "{mode}"
        );
        f.assert_failed();
    }
}

#[tokio::test]
async fn execution_rejects_provider_substitution_and_resource_parameter_rebinding() {
    for field in [
        "operation",
        "provider",
        "target",
        "digest",
        "path",
        "max_file_bytes",
        "max_entries",
    ] {
        let mut f = Fixture::new(&ArtifactOperation::PeResources, "success", false);
        match field {
            "operation" => f.response["operation"] = json!("inspect_managed_artifact"),
            "provider" => f.response["provider"]["id"] = json!("rea-dotnet-static"),
            "target" => {
                f.response["subject"]["local_path"] = json!(f.root.path().join("other.exe"))
            }
            "digest" => {
                f.response["subject"]["digest"]["sha256"] = json!("9".repeat(64));
                f.response["normalized_result"]["artifact"]["sha256"] = json!("9".repeat(64));
            }
            "path" => f.response["parameters"][field] = json!(f.root.path().join("other.exe")),
            _ => f.response["parameters"][field] = json!(1),
        }
        f.dispatcher(&ArtifactOperation::PeResources, "success");
        assert!(
            inspect_artifact(&f.config, &f.request, ArtifactOperation::PeResources)
                .await
                .is_err(),
            "{field}"
        );
        f.assert_failed();
    }
}

#[test]
fn summarizer_rejects_missing_or_malformed_envelope_fields_for_each_operation() {
    let temp = tempfile::tempdir().unwrap();
    let target_path = temp.path().join("synthetic.exe");
    std::fs::write(&target_path, [0_u8; 32]).unwrap();
    let target = target_path.as_path();
    let digest = hash(&[0_u8; 32]);
    for operation in operations() {
        let encoded = serde_json::to_value(operation).unwrap();
        let pristine = evidence(target, &operation, &digest);
        assert!(project(
            &pristine,
            target,
            serde_json::from_value(encoded.clone()).unwrap(),
            Some(&digest)
        )
        .is_ok());
        for field in [
            "analysis_profile",
            "raw_result",
            "parameters",
            "provider",
            "subject",
            "coverage",
        ] {
            let mut value = pristine.clone();
            if field == "coverage" {
                value["normalized_result"]
                    .as_object_mut()
                    .unwrap()
                    .remove(field);
            } else {
                value.as_object_mut().unwrap().remove(field);
            }
            assert!(
                project(
                    &value,
                    target,
                    serde_json::from_value(encoded.clone()).unwrap(),
                    Some(&digest)
                )
                .is_err(),
                "missing {field}: {encoded}"
            );
        }
        for (pointer, replacement) in [
            ("/operation", json!("execute_arbitrary_target")),
            ("/provider/id", json!("wrong-provider")),
            (
                "/predicate_type",
                json!("rea.javascript-application-analysis"),
            ),
            ("/confidence", json!("derived")),
            ("/authority", json!("runtime-observation")),
            ("/evidence_id", json!("ev_not-a-digest")),
            ("/subject/local_path", json!("/synthetic/elsewhere.exe")),
            ("/subject/digest/sha256", json!("2".repeat(64))),
            ("/limitations", json!([false])),
        ] {
            let mut value = pristine.clone();
            *value.pointer_mut(pointer).unwrap() = replacement;
            assert!(
                project(
                    &value,
                    target,
                    serde_json::from_value(encoded.clone()).unwrap(),
                    Some(&digest)
                )
                .is_err(),
                "{pointer}: {encoded}"
            );
        }
        assert!(project(
            &pristine,
            target,
            serde_json::from_value(encoded).unwrap(),
            Some(&"3".repeat(64))
        )
        .is_err());
    }
    assert!(summarize_artifact(b"{bad-json", target, ArtifactOperation::Inventory, None).is_err());
    assert!(summarize_artifact(b"[]", target, ArtifactOperation::PeResources, None).is_err());
}

#[test]
fn summarizer_rejects_wrong_fixed_parameters_and_resource_path_or_numeric_types() {
    let temp = tempfile::tempdir().unwrap();
    let target_path = temp.path().join("synthetic.exe");
    std::fs::write(&target_path, [0_u8; 32]).unwrap();
    let target = target_path.as_path();
    let digest = hash(&[0_u8; 32]);
    for operation in operations() {
        let mut v = evidence(target, &operation, &digest);
        v["parameters"] = match operation {
            ArtifactOperation::Inventory => json!({"integrity_policy":"record-and-continue"}),
            ArtifactOperation::PeResources => {
                json!({"path":"/other.exe","max_file_bytes":1048576,"max_entries":64})
            }
            _ => json!({"execute":true}),
        };
        assert!(project(&v, target, operation, Some(&digest)).is_err());
    }
    for bad in [
        json!(null),
        json!(false),
        json!("64"),
        json!(-1),
        json!(0),
        json!(1.5),
    ] {
        for field in ["max_entries", "max_file_bytes"] {
            let mut v = evidence(target, &ArtifactOperation::PeResources, &digest);
            v["parameters"][field] = bad.clone();
            assert!(
                project(&v, target, ArtifactOperation::PeResources, Some(&digest)).is_err(),
                "{field}: {bad}"
            );
        }
    }
}

#[test]
fn inventory_nested_evidence_and_manifest_digest_must_agree() {
    let temp = tempfile::tempdir().unwrap();
    let target_path = temp.path().join("synthetic.exe");
    std::fs::write(&target_path, [0_u8; 32]).unwrap();
    let target = target_path.as_path();
    let digest = hash(&[0_u8; 32]);
    for pointer in [
        "/normalized_result/subject/root_sha256",
        "/normalized_result/substeps/0/evidence/subject/digest/sha256",
        "/normalized_result/substeps/0/evidence/normalized_result/manifest/root_sha256",
    ] {
        let mut v = evidence(target, &ArtifactOperation::Inventory, &digest);
        *v.pointer_mut(pointer).unwrap() = json!("2".repeat(64));
        assert!(
            project(&v, target, ArtifactOperation::Inventory, Some(&digest)).is_err(),
            "{pointer}"
        );
    }
    let mut v = evidence(target, &ArtifactOperation::Inventory, &digest);
    v["normalized_result"]["substeps"][0]["evidence"]["operation"] = json!("extract_artifact");
    assert!(project(&v, target, ArtifactOperation::Inventory, Some(&digest)).is_err());
}

#[test]
fn unavailable_and_partial_coverage_are_preserved_without_runtime_or_reconstruction_promotion() {
    let temp = tempfile::tempdir().unwrap();
    let target_path = temp.path().join("synthetic.exe");
    std::fs::write(&target_path, [0_u8; 32]).unwrap();
    let target = target_path.as_path();
    let digest = hash(&[0_u8; 32]);
    for operation in operations() {
        let mut v = evidence(target, &operation, &digest);
        match operation {
            ArtifactOperation::Inventory => {
                v["normalized_result"]["coverage"]["status"] = json!("partial")
            }
            ArtifactOperation::PeResources => {
                // Pinned upstream admits complete resources only; partial is invalid.
                v["normalized_result"]["coverage"]["status"] = json!("partial");
                assert!(project(&v, target, operation, Some(&digest)).is_err());
                continue;
            }
            _ => v["normalized_result"]["coverage"]["state"] = json!("unavailable"),
        }
        let expected = v["normalized_result"]["coverage"].clone();
        let report = project(&v, target, operation, Some(&digest)).unwrap();
        assert_eq!(report["coverage"], expected);
        assert_eq!(report["runtime_verified"], false);
        assert_eq!(report["reconstruction_authorized"], false);
        assert!(report["limitations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x.as_str().unwrap().contains("Synthetic")));
    }
}

struct RestoreEnvironment(Vec<(&'static str, Option<std::ffi::OsString>)>);
impl Drop for RestoreEnvironment {
    fn drop(&mut self) {
        for (key, value) in &self.0 {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }
}

#[tokio::test]
async fn inherited_secrets_and_node_injection_are_suppressed() {
    // Run this process-global environment test with --test-threads=1.
    let f = Fixture::new(&ArtifactOperation::Inventory, "success", false);
    let keys = [
        "REE_TEST_SECRET",
        "NODE_OPTIONS",
        "NODE_PATH",
        "REA_CONFIG",
        "OPENAI_API_KEY",
    ];
    let _restore = RestoreEnvironment(
        keys.iter()
            .map(|&key| (key, std::env::var_os(key)))
            .collect(),
    );
    for key in keys {
        std::env::set_var(key, "synthetic-forbidden-value");
    }
    std::env::set_var("NODE_OPTIONS", "--require=synthetic-nonexistent-module");
    let result = inspect_artifact(&f.config, &f.request, ArtifactOperation::Inventory).await;
    assert!(
        result.is_ok(),
        "inherited injection reached controlled dispatcher: {result:?}"
    );
    assert_eq!(f.receipt()["state"], "complete");
}
