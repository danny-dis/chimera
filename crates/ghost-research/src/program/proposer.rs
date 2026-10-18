//! Adaptive proposal admission uses the same durable attempt ledger as workloads.
use super::context::Context;
use super::{
    event, now_ms,
    proposal_wire::{self, Proposal},
    proposer_process, ProgramResult, MAX_BYTES,
};
use crate::adapters::artifact_store::FileArtifactStore;
use crate::campaign::{project, CampaignEvent, Purpose};
use crate::contracts::CandidateConfig;
use crate::identity::artifact_digest;
use crate::pilot::wire::Scores;
use crate::ports::ArtifactStore;
use serde_json::{json, Value};
use std::time::Duration;

pub(super) enum Next {
    Candidate(CandidateConfig),
    Rejected,
    Stop,
}
pub(super) async fn next(
    cx: &mut Context,
    sequence: usize,
    baseline: &Scores,
    observations: &[Value],
    feedback: &mut Vec<Value>,
) -> ProgramResult<Next> {
    cx.snapshot = super::control::retry(|| cx.store.load(&cx.id), false)?;
    let ledger = project(&cx.snapshot)?;
    let policy = ledger
        .adaptive
        .as_ref()
        .ok_or("missing adaptive configuration")?
        .clone();
    let plan = cx.snapshot.plan();
    let wall = plan
        .budgets
        .max_wall_time_ms
        .checked_sub(
            now_ms()?
                .checked_sub(ledger.started_ms)
                .ok_or("campaign clock regressed")?,
        )
        .ok_or("campaign expired")?;
    let live = plan
        .budgets
        .max_wall_time_ms
        .checked_sub(cx.live.elapsed().as_millis().try_into()?)
        .ok_or("live campaign expired")?;
    let deadline_ms = policy
        .max_proposal_time_ms
        .min(plan.budgets.max_trial_time_ms)
        .min(wall)
        .min(live);
    if deadline_ms == 0 {
        return Err("proposal deadline exhausted".into());
    }
    let development = observations.iter().map(|v| json!({"trial_id":v["trial_id"],"config":v["config"],"scores":v["scores"]["summary"],"improves_baseline":v["selection_improves"]})).collect::<Vec<_>>();
    let mut request_value = json!({"endpoint":policy.endpoint,"model":policy.model,"timeout_ms":deadline_ms,"feedback":{"sequence":sequence,"objective":plan.question,"baseline_config":cx.bundle.baseline,"baseline_scores":baseline.summary,"observations":development,"proposal_feedback":feedback,"remaining_proposals":policy.max_proposals.saturating_sub(sequence as u32),"context_byte_budget":plan.budgets.max_context_bytes}});
    if let Some(context) = super::harness::request_context(
        &cx.root,
        &cx.bundle,
        policy.max_proposals,
        sequence,
        baseline,
        observations,
    )? {
        let attempts = ledger
            .attempts
            .values()
            .filter(|a| a.purpose == Purpose::Proposal)
            .count();
        if attempts != sequence {
            return Err("harness proposal sequence differs from durable attempts".into());
        }
        request_value["harness"] = context.clone();
        request_value["feedback"]["harness"] = context;
    }
    let request = serde_json::to_vec(&request_value)?;
    if request.len() > 262_144 {
        return Err("proposal feedback exceeds request bound".into());
    }
    let id = format!("proposal-{sequence:03}");
    let digest = artifact_digest(&request);
    super::materialization::before_trial(&cx.root, ledger.evidence_limit)?;
    cx.apply(event(CampaignEvent::ReserveScheduled {
        attempt_id: id.clone(),
        candidate_digest: digest.clone(),
        purpose: Purpose::Proposal,
        now_ms: now_ms()?,
        bytes: crate::campaign::disk::PROPOSAL_CAPACITY,
        dataset_digest: plan.benchmark_digest.clone(),
    }))?;
    cx.apply(event(CampaignEvent::LaunchIntent {
        attempt_id: id.clone(),
        nonce: digest.as_str().to_owned(),
        now_ms: now_ms()?,
    }))?;
    let directory = cx.root.join("runs").join(&cx.id).join(&id);
    let observation = proposer_process::Call {
        root: &cx.root,
        study_id: &cx.id,
        directory: &directory,
        python: &cx.bundle.python,
        python_digest: &cx.bundle.python_digest,
        request: &request,
        deadline: Duration::from_millis(deadline_ms),
    }
    .execute()
    .await?;
    let current = super::control::retry(|| cx.store.load(&cx.id), false)?;
    let current_ledger = project(&current)?;
    let cancelled = current_ledger.cancel_requested;
    cx.snapshot = current;
    let decoded = observation
        .raw
        .as_ref()
        .ok_or_else(|| "proposal process failed".into())
        .and_then(|raw| proposal_wire::decode(raw));
    let mut accepted = decoded.is_ok() && !cancelled && observation.elapsed_ms <= deadline_ms;
    let mut outcome = Next::Rejected;
    if accepted {
        match decoded {
            Ok(Proposal::Candidate { config, .. }) => {
                let candidate = artifact_digest(&serde_json::to_vec(&config)?);
                let duplicate = candidate == cx.snapshot.plan().baseline_digest
                    || current_ledger
                        .admitted_candidates
                        .values()
                        .any(|c| c == &config);
                if duplicate {
                    accepted = false;
                } else {
                    outcome = Next::Candidate(config);
                }
            }
            Ok(Proposal::Stop { .. }) => outcome = Next::Stop,
            Err(_) => unreachable!("checked proposal"),
        }
    }
    let diagnostic = json!({"proposal_id":id,"accepted":accepted,"rejected":!accepted,"reason":if accepted {"valid_response"} else {"invalid_duplicate_failed_or_late_proposal"},"unknown_effect":observation.unknown_effect,"server_work_completion":"unmeasured"});
    let artifacts = FileArtifactStore::open(cx.root.join("artifacts"), MAX_BYTES)?;
    let mut references = observation.artifacts;
    references.push(artifacts.put(&serde_json::to_vec(&diagnostic)?)?);
    let settled = if accepted {
        CampaignEvent::ProposalObserved {
            attempt_id: id.clone(),
            raw_response: String::from_utf8(observation.raw.ok_or("missing accepted response")?)?,
            now_ms: now_ms()?,
            elapsed_ms: observation.elapsed_ms,
            artifacts: references,
        }
    } else {
        CampaignEvent::Observed {
            attempt_id: id.clone(),
            successful: false,
            unknown_effect: observation.unknown_effect,
            now_ms: now_ms()?,
            elapsed_ms: observation.elapsed_ms,
            artifacts: references,
        }
    };
    cx.apply(event(settled))?;
    super::materialization::verify(&cx.root, project(&cx.snapshot)?.reserved_bytes())?;
    feedback.push(diagnostic);
    if observation.unknown_effect {
        return Err("unknown proposal/service effect; automatic retry refused".into());
    }
    if project(&cx.snapshot)?.cancel_requested {
        return Err("proposal cancellation cleanup persisted".into());
    }
    if let Next::Candidate(config) = &outcome {
        cx.apply(event(CampaignEvent::AdmitCandidate {
            proposal_id: id,
            config: config.clone(),
        }))?;
    }
    Ok(outcome)
}
