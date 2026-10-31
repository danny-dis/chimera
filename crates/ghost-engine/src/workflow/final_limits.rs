use ghost_core::error::{Error, Result};
use serde::{Deserialize, Serialize};

/// Explicit trusted-local policy caps, not measured hardware minimums.
/// This primitive validates limits only; it does not enforce execution accounting.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FinalCorrectionLimits {
    /// Maximum final-correction repairs; zero disables repairs.
    pub max_repairs: u32,
    /// Intended total of ordinary calls, internal slice retries and final-correction calls.
    /// Worker calls are not underlying model generations: an agentic worker may make many.
    pub max_worker_calls: u32,
    pub final_timeout_secs: u64,
}

impl FinalCorrectionLimits {
    pub fn validate(&self) -> Result<()> {
        if self.max_repairs > 2 {
            return Err(Error::Validation("max_repairs must be in 0..=2".into()));
        }
        if !(1..=64).contains(&self.max_worker_calls) {
            return Err(Error::Validation(
                "max_worker_calls must be in 1..=64".into(),
            ));
        }
        if !(1..=600).contains(&self.final_timeout_secs) {
            return Err(Error::Validation(
                "final_timeout_secs must be in 1..=600".into(),
            ));
        }
        Ok(())
    }
}
