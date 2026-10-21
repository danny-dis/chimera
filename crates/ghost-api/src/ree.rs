//! Server-owned authorization/configuration for static inspection jobs.
use ghost_core::error::{Error, Result};
use serde::Deserialize;
use std::{path::PathBuf, sync::Arc};

pub(crate) fn inspection_result(receipt: ghost_ree::factory::FactoryReceipt) -> serde_json::Value {
    use ghost_core::runlog::InvestigationState;
    let state = match receipt.state {
        InvestigationState::Complete => "inspected",
        InvestigationState::Failed => "failed",
        InvestigationState::Cancelled => "cancelled",
        InvestigationState::PublicationFailed => "publication_failed",
    };
    serde_json::json!({"kind":"static_inspection", "investigation_state":state,
        "runtime_verified":false, "receipt":receipt})
}

#[derive(Debug)]
pub struct ReeConfig {
    pub provider: Arc<ghost_ree::Config>,
    pub allowed_root: PathBuf,
    pub record_root: PathBuf,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    target: PathBuf,
    trusted_local: bool,
}
impl ReeConfig {
    pub fn request(&self, input: &serde_json::Value) -> Result<ghost_ree::factory::FactoryRequest> {
        let validate = || -> anyhow::Result<ghost_ree::factory::FactoryRequest> {
            anyhow::ensure!(
                self.allowed_root.is_absolute() && self.record_root.is_absolute(),
                "absolute server scope/record paths required"
            );
            let input: Input = serde_json::from_value(input.clone())?;
            anyhow::ensure!(
                input.trusted_local,
                "explicit trusted-local acknowledgment required"
            );
            let allowed = std::fs::canonicalize(&self.allowed_root)?;
            let record = std::fs::canonicalize(&self.record_root)?;
            anyhow::ensure!(
                allowed.is_dir() && record.is_dir(),
                "server scope and record roots must exist"
            );
            let target = if input.target.is_absolute() {
                input.target
            } else {
                allowed.join(input.target)
            };
            let target = ghost_ree::validate_input_scope(&self.provider, &allowed, &target)?;
            ghost_ree::factory::validate_record_placement(&record, &target)?;
            Ok(ghost_ree::factory::FactoryRequest {
                repo: record,
                allowed_root: allowed,
                target,
                trusted_local: true,
            })
        };
        validate().map_err(|e| Error::Validation(format!("static inspection admission: {e:#}")))
    }
}
