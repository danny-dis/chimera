use super::{
    journal::Journal,
    publication_capture,
    publication_ledger::{FilePin, Ledger, Outcome},
    publication_prepare::{self, Prepared},
    publication_receipt, Plan, WorkflowState,
};
use ghost_core::error::{Error, Result};
use ghost_process::{CaptureReceipt, Termination};

pub(super) async fn complete(
    plan: &Plan,
    journal: &Journal,
    state: &mut WorkflowState,
) -> Result<()> {
    if !state.accepted {
        let (_, ledger) = publication_prepare::prepare_publication(plan, journal, state).await?;
        ledger.ensure_unchanged()?;
        state.accepted = true;
        journal.save(state)?;
    }
    let (prepared, mut ledger) =
        publication_prepare::load_prepared_publication(plan, journal, state).await?;
    match ledger.outcome().clone() {
        Outcome::Pending => publish(plan, journal, state, &prepared, &mut ledger).await,
        Outcome::Running { attempt } => {
            ledger.unknown(
                attempt,
                "controller interrupted; publication effects unknown, never replayed",
            )?;
            Err(blocked())
        }
        Outcome::Unknown { .. } => Err(blocked()),
        Outcome::Accepted { receipt, .. } => {
            verify(plan, journal, state, &prepared, &receipt).await?;
            ledger.ensure_unchanged()?;
            journal.checkpoint_publication(prepared.fingerprint(), prepared.attempt())
        }
    }
}

pub(super) async fn publish(
    plan: &Plan,
    journal: &Journal,
    state: &WorkflowState,
    prepared: &Prepared,
    ledger: &mut Ledger,
) -> Result<()> {
    journal.checkpoint(state)?;
    if std::fs::read_dir(&prepared.request().attempt_dir)?
        .next()
        .is_some()
    {
        return Err(Error::Validation(
            "Pending publication attempt is not empty; no dispatch permitted".into(),
        ));
    }
    ledger.begin(prepared.attempt())?;
    let result: Result<()> = async {
        journal.begin_effect(prepared.attempt())?;
        let policy = plan.publication.as_ref().unwrap();
        let capture = publication_capture::invoke(
            policy,
            prepared.path(),
            prepared.fingerprint(),
            &prepared.request().attempt_dir,
            None,
        )
        .await?;
        let pin = publication_prepare::file_pin(
            &prepared.request().attempt_dir.join("helper.capture.json"),
        )?;
        require_capture(&capture)?;
        unchanged(plan, journal, state, prepared).await?;
        ledger.ensure_unchanged()?;
        let path = journal.root.join("publication-receipt.json");
        let receipt = publication_receipt::accept(prepared, pin, &path)?;
        verify(plan, journal, state, prepared, &receipt).await?;
        ledger.ensure_unchanged()?;
        ledger.accept(prepared.attempt(), receipt)?;
        Ok(())
    }
    .await;
    if let Err(error) = result {
        // Do not overwrite an accepted/poisoned ledger after an acknowledgement error.
        if matches!(ledger.outcome(), Outcome::Running { .. }) {
            let reason = error.to_string();
            let end = reason
                .char_indices()
                .map(|(i, _)| i)
                .take_while(|i| *i <= 4096)
                .last()
                .unwrap_or(0);
            let reason = if reason.len() > 4096 {
                &reason[..end]
            } else {
                &reason
            };
            ledger.unknown(prepared.attempt(), reason)?;
        }
        return Err(error);
    }
    journal.checkpoint_publication(prepared.fingerprint(), prepared.attempt())
}

async fn verify(
    plan: &Plan,
    journal: &Journal,
    state: &WorkflowState,
    prepared: &Prepared,
    receipt: &FilePin,
) -> Result<()> {
    let path = journal.root.join("publication-receipt.json");
    let qualification = publication_receipt::verify(prepared, receipt, &path)?;
    let capture = publication_capture::invoke(
        plan.publication.as_ref().unwrap(),
        prepared.path(),
        prepared.fingerprint(),
        &prepared.request().attempt_dir,
        Some(&qualification),
    )
    .await?;
    require_capture(&capture)?;
    publication_receipt::verify_local(&capture.stdout.prefix, prepared, &qualification)?;
    unchanged(plan, journal, state, prepared).await?;
    if publication_receipt::verify(prepared, receipt, &path)? != qualification {
        return Err(Error::Validation(
            "original qualification pin changed during local verification".into(),
        ));
    }
    Ok(())
}

async fn unchanged(
    plan: &Plan,
    journal: &Journal,
    state: &WorkflowState,
    prepared: &Prepared,
) -> Result<()> {
    let (current, ledger) =
        publication_prepare::load_prepared_publication(plan, journal, state).await?;
    if current.bytes() != prepared.bytes() || current.attempt() != prepared.attempt() {
        return Err(Error::Validation(
            "publication request changed during execution".into(),
        ));
    }
    ledger.ensure_unchanged()
}

fn require_capture(capture: &CaptureReceipt) -> Result<()> {
    if capture.termination != Termination::Exited
        || !capture.status.is_some_and(|s| s.success())
        || !capture.stdout.complete
        || !capture.stderr.complete
        || capture.error.is_some()
        || capture.sink_error.is_some()
        || capture.cleanup_error.is_some()
    {
        return Err(Error::Execution("publication helper did not complete a valid bounded capture; retain evidence and never replay".into()));
    }
    Ok(())
}
fn blocked() -> Error {
    Error::Execution(
        "publication blocked by unknown effects; inspect retained attempt, no publication replayed"
            .into(),
    )
}
