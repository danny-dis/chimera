//! Synthetic discovery envelopes: no real engine or semantic-ID qualification.
use ghost_ree::native::{summarize_native, NativeQuery};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tempfile::TempDir;

struct Fixture {
    _directory: TempDir,
    target: PathBuf,
    digest: String,
    query: NativeQuery,
    value: Value,
}
impl Fixture {
    fn new(operation: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let target = directory.path().join("synthetic.dll");
        std::fs::write(&target, b"synthetic-not-an-executable").unwrap();
        let target = target.canonicalize().unwrap();
        let digest = format!("{:x}", Sha256::digest(std::fs::read(&target).unwrap()));
        let decoded = serde_json::from_value::<NativeQuery>(json!({
            "operation":operation,"selector":if operation=="overview" {""} else {"ghost_"}
        }));
        assert!(decoded.is_ok(), "missing discovery query: {decoded:?}");
        let query = decoded.unwrap();
        let provider = json!({"id":"ghidra","name":"Ghidra","version":"12.1.4"});
        let mut profile =
            json!({"provider":provider,"parameters":{"fixture":true},"digest":"b".repeat(64)});
        let (provider, confidence, result) = if operation == "overview" {
            let workflow = json!({"id":"rea-workflow","name":"REA composed investigation workflow","version":"1"});
            profile = json!({"provider":workflow,"parameters":{"upstream_analysis_profile":profile,"workflow_revision":2},"digest":"c".repeat(64)});
            (
                workflow,
                "derived",
                json!({"document":"synthetic.dll","segments":[{"name":".text","start":"0x180001000","end":"0x180001200","length":512}],"segment_count":1,"procedure_count":2,"string_count":0}),
            )
        } else {
            (
                provider,
                "observed",
                json!([{"address":"0x180001000","value":"ghost_scale"},{"address":"0x180001015","value":"ghost_score"}]),
            )
        };
        let value = json!({"evidence_id":format!("ev_{}","a".repeat(64)),
            "subject":{"name":"synthetic.dll","local_path":target,"format":"pe","architecture":"x86_64","digest":{"sha256":digest}},
            "provider":provider,"analysis_profile":profile,"predicate_type":"rea.analysis","operation":query.operation.operation(),
            "parameters":query.parameters(),"raw_result":null,"normalized_result":result,
            "confidence":confidence,"authority":"shipped-artifact","environment":null,
            "limitations":["Provider-defined inventory, not runtime equivalence."],"locations":[],"evidence_links":[]});
        Self {
            _directory: directory,
            target,
            digest,
            query,
            value,
        }
    }
    fn project(&self) -> anyhow::Result<Value> {
        Ok(serde_json::to_value(summarize_native(
            &serde_json::to_vec(&self.value)?,
            &self.target,
            &self.query,
            &self.digest,
        )?)?)
    }
}

#[test]
fn search_preserves_provider_inventory_without_promoting_authority() {
    let f = Fixture::new("search-procedures");
    let report = f.project().unwrap();
    assert_eq!(report["normalized_result"], f.value["normalized_result"]);
    assert_eq!(report["runtime_verified"], false);
    assert_eq!(report["reconstruction_authorized"], false);
}

#[test]
fn search_rejects_invalid_canonical_addresses_and_duplicate_identities() {
    for result in [
        json!([{"address":"not-address","value":"ghost_scale"}]),
        json!([{"address":"0x180001000","value":"ghost_scale"},{"address":"0x180001000","value":"ghost_score"}]),
        json!([{"address":"0x1","value":"first"},{"address":"0x0001","value":"second"}]),
        json!([{"address":"A:0x1","value":"first"},{"address":"%41:0x01","value":"second"}]),
    ] {
        let mut f = Fixture::new("search-procedures");
        f.value["normalized_result"] = result;
        assert!(f.project().is_err(), "accepted invalid discovery identity");
    }
}

#[test]
fn overview_requires_no_selector_and_preserves_derived_workflow_identity() {
    let f = Fixture::new("overview");
    f.query.validate().unwrap();
    assert_eq!(f.query.parameters(), json!({}));
    assert_eq!(
        f.query.arguments("C:/native.dll"),
        vec!["inspect", "C:/native.dll", "--provider=ghidra", "--json"]
    );
    let report = f.project().unwrap();
    assert_eq!(report["confidence"], "derived");
    assert_eq!(report["authority"], "shipped-artifact");
    assert_eq!(report["provider"], f.value["provider"]);
    assert_eq!(report["normalized_result"], f.value["normalized_result"]);
    assert_eq!(report["runtime_verified"], false);
}

#[test]
fn overview_rejects_wrong_upstream_identity_revision_counts_and_observed_promotion() {
    for (pointer, value) in [
        (
            "/analysis_profile/parameters/upstream_analysis_profile/provider/id",
            json!("other"),
        ),
        ("/analysis_profile/parameters/workflow_revision", json!(1)),
        ("/normalized_result/segment_count", json!(2)),
        ("/normalized_result/segments/0/length", json!(511)),
        ("/normalized_result/procedure_count", json!(-1)),
        ("/confidence", json!("observed")),
    ] {
        let mut f = Fixture::new("overview");
        *f.value.pointer_mut(pointer).unwrap() = value;
        assert!(f.project().is_err(), "accepted invalid {pointer}");
    }
}

#[test]
fn overview_does_not_silently_ignore_supplied_selectors() {
    let mut f = Fixture::new("overview");
    f.query.selector = "unused-function".into();
    assert!(f.query.validate().is_err());
}

#[test]
fn discovery_space_alias_comparison_does_not_rewrite_provider_coordinates() {
    let mut f = Fixture::new("overview");
    f.value["normalized_result"]["segments"][0]["start"] = json!("A:0x180001000");
    f.value["normalized_result"]["segments"][0]["end"] = json!("%41:0x180001200");
    let report = f
        .project()
        .expect("equivalent encoded address-space endpoints");
    assert_eq!(report["normalized_result"], f.value["normalized_result"]);

    let mut f = Fixture::new("search-procedures");
    f.value["normalized_result"] = json!([
        {"address":"A:0x0001","value":"first"},
        {"address":"%42:0x0001","value":"second"}
    ]);
    let report = f
        .project()
        .expect("different address spaces remain distinct");
    assert_eq!(report["normalized_result"], f.value["normalized_result"]);
}
