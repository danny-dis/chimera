//! Prepare approved workflow inputs without executing workers or checks.
mod publish;
mod render;
mod types;
mod validate;

use ghost_core::error::{Error, Result};
use std::collections::BTreeMap;

pub use publish::publish_new;

/// Immutable compiler output; publication always performs native admission.
pub struct CompiledBundle {
    files: BTreeMap<String, Vec<u8>>,
}

/// Compile exact operator-approved inputs. Commands remain trusted-local authority.
pub fn compile(
    original: &[u8],
    contract_json: &[u8],
    proposal_json: &[u8],
    operator_bindings_json: &[u8],
) -> Result<CompiledBundle> {
    for input in [
        original,
        contract_json,
        proposal_json,
        operator_bindings_json,
    ] {
        if input.is_empty() || input.len() > 128 * 1024 {
            return Err(Error::Validation(
                "app contract inputs require 1..=131072 bytes each".into(),
            ));
        }
        std::str::from_utf8(input)
            .map_err(|_| Error::Validation("app contract inputs must be UTF-8".into()))?;
    }
    let contract: types::Contract = serde_json::from_slice(contract_json)?;
    let proposal: types::Proposal = serde_json::from_slice(proposal_json)?;
    let bindings: types::Bindings = serde_json::from_slice(operator_bindings_json)?;
    validate::validate(
        original,
        &contract,
        &proposal,
        &bindings,
        contract_json,
        proposal_json,
    )?;
    let files = render::render(
        original,
        contract_json,
        proposal_json,
        operator_bindings_json,
        &contract,
        &proposal,
        &bindings,
    )?;
    Ok(CompiledBundle { files })
}
