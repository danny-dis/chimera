//! Bounded Harness2-style refinement of the registered context-selection component.
mod experience;
mod exposure;
pub(crate) use exposure::protect_capture;
mod publication;
mod refinement;
use super::ProgramResult;
pub use experience::{capture, report, validate_frozen, Experience, Frozen};
pub(crate) use publication::annotate;
pub use refinement::request_context;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub schema_version: u32,
    pub rounds: u32,
    pub experience_studies: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    General,
    Domain,
    Compose,
}

impl Policy {
    pub fn validate(&self, max_proposals: u32) -> ProgramResult<()> {
        if self.schema_version != 1
            || !(1..=4).contains(&self.rounds)
            || max_proposals != self.rounds * 3
            || self.experience_studies.len() > 4
        {
            return Err(
                "harness policy requires 1..4 rounds and exactly three proposal slots per round"
                    .into(),
            );
        }
        let mut ids = BTreeSet::new();
        for id in &self.experience_studies {
            if id.is_empty()
                || id.len() > 64
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                || !ids.insert(id)
            {
                return Err("invalid or duplicate harness experience study".into());
            }
        }
        Ok(())
    }

    pub fn stage(&self, sequence: usize) -> ProgramResult<(usize, Stage)> {
        self.validate(self.rounds.saturating_mul(3))?;
        if sequence >= self.rounds as usize * 3 {
            return Err("harness stage budget exhausted".into());
        }
        Ok((
            sequence / 3 + 1,
            match sequence % 3 {
                0 => Stage::General,
                1 => Stage::Domain,
                _ => Stage::Compose,
            },
        ))
    }
}
