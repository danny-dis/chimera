use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
pub const PIN: &str = "f75b1a416ba67b8421e7dbd248160afedb79581f";
#[derive(Debug, Serialize, Deserialize)]
pub struct Operation {
    pub name: String,
    pub cli_commands: Vec<String>,
    pub mcp_only: bool,
    pub qualified: bool,
    pub prerequisites: Value,
    pub effects: Value,
    pub source_ids: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct ParityCatalog {
    pub schema_version: u32,
    pub research_source: Value,
    pub installed_release: Value,
    pub operations: Vec<Operation>,
    pub counts: Value,
    pub cli: Vec<Value>,
    pub source_reconciliation: Value,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualificationReceipt {
    pub operation: String,
    pub upstream_commit: String,
    pub upstream_version: String,
    pub platform: String,
    pub factory_source_sha256: String,
    pub factory_binary_sha256: String,
    pub receipt_sha256: String,
    pub evidence_sha256: String,
    pub outcome: String,
    pub independently_verified: bool,
    pub operational_exposure: bool,
    pub prerequisites_verified: bool,
    pub equivalent_evidence_verified: bool,
    pub uncertainty_preserved: bool,
    pub failure_paths_verified: bool,
}
#[derive(Debug, Serialize)]
pub struct Coverage {
    pub qualified_operations: usize,
    pub total_operations: usize,
    pub parity_qualified: bool,
    pub unqualified: Vec<String>,
    pub blockers: Vec<String>,
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// This summarizes supplied independently verified attestations, not proof of their
/// truth. Receipt/evidence SHA fields need external read-back verification before use.
impl ParityCatalog {
    pub fn coverage(
        &self,
        receipts: &[QualificationReceipt],
        platform: &str,
        source: &str,
        binary: &str,
    ) -> Coverage {
        let mut by_name: HashMap<&str, Vec<&QualificationReceipt>> = HashMap::new();
        for receipt in receipts {
            by_name.entry(&receipt.operation).or_default().push(receipt);
        }
        let mut unqualified = Vec::new();
        for operation in &self.operations {
            let valid = by_name.get(operation.name.as_str()).is_some_and(|rows| {
                rows.len() == 1 && {
                    let r = rows[0];
                    r.upstream_commit == PIN
                        && r.upstream_version == "6.4.0"
                        && r.platform == platform
                        && r.factory_source_sha256 == source
                        && r.factory_binary_sha256 == binary
                        && digest(source)
                        && digest(binary)
                        && digest(&r.receipt_sha256)
                        && digest(&r.evidence_sha256)
                        && r.outcome == "passed"
                        && r.independently_verified
                        && r.operational_exposure
                        && r.prerequisites_verified
                        && r.equivalent_evidence_verified
                        && r.uncertainty_preserved
                        && r.failure_paths_verified
                }
            });
            if !valid {
                unqualified.push(operation.name.clone());
            }
        }
        let mut blockers = Vec::new();
        if !unqualified.is_empty() {
            blockers.push("operation qualifications missing, stale, duplicated or failed".into());
        }
        if self.cli.iter().any(|c| c["classification"] == "cli-only") {
            blockers.push(
                "CLI-only administration/workflows need separate exposure and qualification".into(),
            );
        }
        if self.source_reconciliation["release_equals_source"] != true {
            blockers.push("installed release and research-source surfaces differ; source-only operations are not available from this package".into());
        }
        Coverage {
            qualified_operations: self.operations.len() - unqualified.len(),
            total_operations: self.operations.len(),
            parity_qualified: blockers.is_empty(),
            unqualified,
            blockers,
        }
    }
}
pub fn catalog() -> Result<ParityCatalog> {
    let catalog: ParityCatalog =
        serde_json::from_str(include_str!("../../../tasks/ree/parity.json"))?;
    ensure!(
        catalog.schema_version == 1
            && catalog.research_source["git_commit"] == PIN
            && catalog.installed_release["version"] == "6.4.0",
        "wrong pinned catalogue identity"
    );
    let names: HashSet<_> = catalog.operations.iter().map(|o| o.name.as_str()).collect();
    ensure!(
        names.len() == catalog.operations.len() && names.len() == 170,
        "incomplete or duplicate catalogue"
    );
    ensure!(
        catalog.counts["release_contracts"]
            .as_u64()
            .context("missing count")?
            == names.len() as u64,
        "incorrect catalogue total"
    );
    ensure!(
        catalog
            .operations
            .iter()
            .all(|o| !o.qualified && !o.source_ids.is_empty()),
        "catalogue is not execution qualification"
    );
    Ok(catalog)
}
