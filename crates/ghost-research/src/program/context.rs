use super::runner::fault;
#[cfg(test)]
mod cancellation_boundary_tests;
use super::{bundle, event, execution::Trial, now_ms, ProgramResult, MAX_BYTES};
use crate::adapters::{
    artifact_store::FileArtifactStore,
    file_store::{CampaignGuard, FileStudyStore},
};
use crate::campaign::{project, reservation_bytes, CampaignEvent, Purpose};
use crate::compare::{self, CaseIdentity, ComparisonIdentity, ComparisonInput, PolicyViolation};
use crate::contracts::{CandidateConfig, EvidenceKind};
use crate::identity::artifact_digest;
use crate::pilot::wire::{Benchmark, Scores};
use crate::ports::ArtifactStore;
use crate::state::{StudyEvent, StudySnapshot, StudyStatus};
use std::path::PathBuf;
use std::time::{Duration, Instant};
pub(super) struct Context {
    pub root: PathBuf,
    pub id: String,
    pub store: FileStudyStore,
    pub owner: CampaignGuard,
    pub snapshot: StudySnapshot,
    pub bundle: bundle::Bundle,
    pub live: Instant,
}
impl Context {
    fn remaining(&self) -> ProgramResult<Duration> {
        let plan = self.snapshot.plan();
        let ledger = project(&self.snapshot)?;
        let now = now_ms()?;
        if now < ledger.last_ms {
            return Err("campaign clock regressed".into());
        }
        let elapsed = now
            .checked_sub(ledger.started_ms)
            .ok_or("campaign clock regressed")?;
        let wall = plan
            .budgets
            .max_wall_time_ms
            .checked_sub(elapsed)
            .ok_or("campaign expired")?;
        let live = plan
            .budgets
            .max_wall_time_ms
            .checked_sub(self.live.elapsed().as_millis().try_into()?)
            .ok_or("live campaign expired")?;
        let remaining = Duration::from_millis(wall.min(live).min(plan.budgets.max_trial_time_ms));
        if remaining.is_zero() {
            return Err("campaign deadline reached".into());
        }
        Ok(remaining)
    }
    pub fn apply(&mut self, event: StudyEvent) -> ProgramResult<()> {
        self.snapshot = super::control::retry(
            || {
                let current = self.store.load(&self.id)?;
                let cancelled = project(&current)?.cancel_requested;
                let mut effective = match &event {
                    StudyEvent::Campaign {
                        event:
                            CampaignEvent::ProposalObserved {
                                attempt_id,
                                now_ms,
                                elapsed_ms,
                                artifacts,
                                ..
                            },
                    } if cancelled => super::event(CampaignEvent::Observed {
                        attempt_id: attempt_id.clone(),
                        successful: false,
                        // ProposalObserved is emitted only for a fully observed,
                        // successful adapter response. Cancellation rejects the
                        // candidate, not the already-known process completion.
                        unknown_effect: false,
                        now_ms: *now_ms,
                        elapsed_ms: *elapsed_ms,
                        artifacts: artifacts.clone(),
                    }),
                    _ => event.clone(),
                };
                if let StudyEvent::Campaign {
                    event: CampaignEvent::Observed { successful, .. },
                } = &mut effective
                {
                    *successful &= !cancelled;
                }
                self.store.apply(&self.owner, current.revision(), effective)
            },
            true,
        )?;
        Ok(())
    }
    pub async fn trial(
        &mut self,
        id: &str,
        config: &CandidateConfig,
        purpose: Purpose,
        dataset: &str,
    ) -> ProgramResult<Option<Scores>> {
        let current = super::control::retry(|| self.store.load(&self.id), false)?;
        if current.status() == StudyStatus::Cancelled || project(&current)?.cancel_requested {
            return Err("study cancelled; retained raw evidence is not late success".into());
        }
        self.snapshot = current;
        let plan = self.snapshot.plan();
        let ledger = project(&self.snapshot)?;
        let elapsed = now_ms()?
            .checked_sub(ledger.started_ms)
            .ok_or("campaign clock regressed")?;
        let wall = plan
            .budgets
            .max_wall_time_ms
            .checked_sub(elapsed)
            .ok_or("campaign expired")?;
        let live = plan
            .budgets
            .max_wall_time_ms
            .checked_sub(self.live.elapsed().as_millis().try_into()?)
            .ok_or("live deadline expired")?;
        let duration = Duration::from_millis(plan.budgets.max_trial_time_ms.min(wall).min(live));
        if duration.is_zero() {
            return Err("campaign deadline reached".into());
        }
        let digest = artifact_digest(&serde_json::to_vec(config)?);
        super::materialization::before_trial(&self.root, ledger.evidence_limit)?;
        let bytes = if ledger.schedule_required {
            crate::campaign::disk::TRIAL_CAPACITY
        } else {
            reservation_bytes(plan)?
        };
        self.apply(event(CampaignEvent::ReserveScheduled {
            attempt_id: id.into(),
            candidate_digest: digest,
            purpose,
            now_ms: now_ms()?,
            bytes,
            dataset_digest: self
                .bundle
                .files
                .get(dataset)
                .ok_or("missing authorized dataset")?
                .digest
                .clone(),
        }))?;
        fault("after_reservation");
        let nonce = artifact_digest(
            format!(
                "{}:{id}:{}:{}",
                self.id,
                self.snapshot.revision(),
                now_ms()?
            )
            .as_bytes(),
        )
        .as_str()
        .to_owned();
        self.apply(event(CampaignEvent::LaunchIntent {
            attempt_id: id.into(),
            nonce: nonce.clone(),
            now_ms: now_ms()?,
        }))?;
        fault("after_launch_intent");
        let base = self.root.join("runs").join(&self.id);
        bundle::validate_path(&base)?;
        std::fs::create_dir_all(&base)?;
        let directory = base.join(id);
        let observation = Trial {
            root: &self.root,
            study_id: &self.id,
            directory: &directory,
            bundle: &self.bundle,
            config,
            dataset,
            deadline: self.remaining()?.min(duration),
            nonce: &nonce,
        }
        .execute()
        .await?;
        fault("after_output");
        super::materialization::verify(&self.root, project(&self.snapshot)?.reserved_bytes())?;
        let current = super::control::retry(|| self.store.load(&self.id), false)?;
        if current.status() == StudyStatus::Cancelled {
            return Err(
                "study cancelled; final evidence remains retained in run directory/artifact store"
                    .into(),
            );
        }
        let cancelled = project(&current)?.cancel_requested;
        self.snapshot = current;
        let scores = observation.scores.filter(|_| {
            !cancelled
                && !observation.unknown_effect
                && self.remaining().is_ok()
                && observation.elapsed_ms <= self.snapshot.plan().budgets.max_trial_time_ms
        });
        self.apply(event(CampaignEvent::Observed {
            attempt_id: id.into(),
            successful: scores.is_some(),
            unknown_effect: observation.unknown_effect,
            now_ms: now_ms()?,
            elapsed_ms: observation.elapsed_ms,
            artifacts: observation.artifacts,
        }))?;
        fault("after_receipt");
        if project(&self.snapshot)?.cancel_requested {
            return Err("cancellation cleanup observation persisted".into());
        }
        Ok(scores)
    }
    pub(super) fn comparison(
        &self,
        baseline: Option<Scores>,
        candidate: Option<Scores>,
        reproduced: bool,
        confirmation: bool,
    ) -> ProgramResult<crate::compare::ComparisonDecision> {
        let artifacts = FileArtifactStore::open(self.root.join("artifacts"), MAX_BYTES)?;
        let benchmark: Benchmark = crate::parse_strict(
            &artifacts.read(&self.bundle.files["benchmark.json"])?,
            MAX_BYTES,
        )?;
        let identity = ComparisonIdentity {
            benchmark_digest: self.snapshot.plan().benchmark_digest.clone(),
            source_digest: self.bundle.files["benchmark.json"].digest.clone(),
            evaluator_digest: self.snapshot.plan().evaluator_digest.clone(),
            policy_digest: self.snapshot.plan().policy_digest.clone(),
            environment_digest: self.bundle.python_digest.clone(),
        };
        Ok(compare::evaluate(&ComparisonInput {
            baseline,
            candidate,
            expected_identity: identity.clone(),
            baseline_identity: Some(identity.clone()),
            candidate_identity: Some(identity),
            expected_coverage: benchmark
                .queries
                .iter()
                .map(|q| CaseIdentity {
                    query_id: q.id.clone(),
                    cohort: q.cohort.clone(),
                    obligations_total: q.obligations.len(),
                })
                .collect(),
            policy_violation: PolicyViolation::None,
            evidence_authoritative: true,
            comparable: true,
            full_fidelity: true,
            reproduced,
            confirmation,
            required_trials_succeeded: true,
            cost_known: true,
            evidence_kind: EvidenceKind::FixtureConformance,
        }))
    }
}
