//! Optional, trusted-local REA-backed reverse engineering adapter.
pub mod artifact;
mod coverage;
mod derived;
mod evidence;
pub mod factory;
pub mod handoff;
pub mod native;
mod native_evidence;
pub mod observation;
mod observation_json;
pub mod parity;
mod provider;
pub mod reconstruction;
mod scope;
pub mod streaming;
pub mod workflows;
pub use evidence::{summarize, Report};
pub use provider::{inspect, Config, Request};

/// Side-effect-free static admission. Execution rechecks the same scope/inventory.
pub fn validate_input_scope(
    config: &Config,
    allowed_root: &std::path::Path,
    target: &std::path::Path,
) -> anyhow::Result<std::path::PathBuf> {
    scope::validate_config(config)?;
    let allowed = std::fs::canonicalize(allowed_root)?;
    let target = std::fs::canonicalize(target)?;
    anyhow::ensure!(
        allowed.is_dir() && target.is_dir() && target.starts_with(&allowed),
        "target must be a directory beneath server allowed root"
    );
    scope::inventory(&target, config)?;
    Ok(target)
}
