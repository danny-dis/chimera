// AutoResearch/SkillOpt-compatible evaluator ports.

use crate::error::Result;
use crate::evolution::{Candidate, Evaluation};
use async_trait::async_trait;

/// Independent evaluator for a capability candidate.
///
/// The implementation MUST be able to reject candidate access to its own
/// evaluator and holdout. It should run outside the mutation surface.
#[async_trait]
pub trait CapabilityEvaluator: Send + Sync {
    async fn evaluate(&self, candidate: &Candidate) -> Result<Evaluation>;
}
