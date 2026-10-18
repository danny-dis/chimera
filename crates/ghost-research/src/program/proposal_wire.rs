//! Narrow model output contract. Model text never supplies authoritative scores.
use super::ProgramResult;
use crate::contracts::CandidateConfig;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Proposal {
    Candidate {
        hypothesis: String,
        predicted_effect: String,
        falsification: String,
        config: CandidateConfig,
    },
    Stop {
        reason: String,
    },
}
pub fn decode(raw: &[u8]) -> ProgramResult<Proposal> {
    let response: serde_json::Value = crate::parse_strict(raw, 65_536)?;
    let choices = response["choices"]
        .as_array()
        .ok_or("missing proposal choices")?;
    if choices.len() != 1
        || choices[0]["finish_reason"] != "stop"
        || !choices[0]["message"]["tool_calls"].is_null()
        || !choices[0]["message"]["function_call"].is_null()
    {
        return Err("incomplete, multiple or tool-bearing proposal response".into());
    }
    let text = choices[0]["message"]["content"]
        .as_str()
        .ok_or("missing proposal content")?;
    let proposal: Proposal = crate::parse_strict(text.as_bytes(), 65_536)?;
    let texts = match &proposal {
        Proposal::Candidate {
            hypothesis,
            predicted_effect,
            falsification,
            config,
        } => {
            config.validate()?;
            vec![hypothesis, predicted_effect, falsification]
        }
        Proposal::Stop { reason } => vec![reason],
    };
    if texts.iter().any(|t| t.trim().is_empty() || t.len() > 2048) {
        return Err("proposal explanations must be nonempty and bounded".into());
    }
    Ok(proposal)
}
