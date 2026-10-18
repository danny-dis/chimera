use super::{experience, validate_frozen};
use crate::contracts::CandidateConfig;
use crate::pilot::wire::Scores;
use crate::program::{bundle::Bundle, ProgramResult};
use serde_json::{json, Value};
use std::path::Path;

pub fn request_context(
    root: &Path,
    bundle: &Bundle,
    max: u32,
    sequence: usize,
    baseline: &Scores,
    observations: &[Value],
) -> ProgramResult<Option<Value>> {
    let Some(frozen) = validate_frozen(root, bundle, max)? else {
        return Ok(None);
    };
    let (round, stage) = frozen.policy.stage(sequence)?;
    let round_start = sequence / 3 * 3;
    let mut current_config = bundle.baseline.clone();
    let mut current_scores = baseline.clone();
    let mut measured = Vec::new();
    for observation in observations {
        let prior = observation["proposal_sequence"]
            .as_u64()
            .ok_or("harness observation lacks proposal sequence")? as usize;
        if prior >= sequence {
            return Err("harness feedback contains future evidence".into());
        }
        let (old_round, old_stage) = frozen.policy.stage(prior)?;
        let config: CandidateConfig = serde_json::from_value(observation["config"].clone())?;
        let score = if observation["scores"].is_null() {
            None
        } else {
            Some(serde_json::from_value::<Scores>(
                observation["scores"].clone(),
            )?)
        };
        if prior < round_start {
            if let Some(score) = &score {
                if crate::compare::selection_improves(baseline, score)
                    && (current_config == bundle.baseline
                        || score.summary.macro_obligation_recall
                            > current_scores.summary.macro_obligation_recall)
                {
                    current_config = config.clone();
                    current_scores = score.clone();
                }
            }
        }
        measured.push(
            json!({"proposal_sequence":prior,"round":old_round,"stage":old_stage,
            "config":config,"scores":score.map(|s|s.summary),"trial_id":observation["trial_id"]}),
        );
    }
    Ok(Some(
        json!({"schema_version":1,"component":"registered_context_selection_config",
        "round":round,"rounds":frozen.policy.rounds,"stage":stage,
        "current_config":current_config,"current_scores":current_scores.summary,
        "measured_probes":measured,
        "experience":frozen.experience.iter().map(experience::evidence::advice).collect::<Vec<_>>(),
        "baseline_always_eligible":true,"authority":"fixed independent evaluator; no automatic adoption"}),
    ))
}
