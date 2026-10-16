use crate::lifecycle;
use ghost_research::program;
use std::future::Future;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Target {
    root: PathBuf,
    study_id: String,
    creates_study: bool,
}

pub fn target(command: &lifecycle::Command) -> Option<Target> {
    match command {
        lifecycle::Command::Run {
            store, study_id, ..
        } => Some(Target {
            root: store.clone(),
            study_id: study_id.clone(),
            creates_study: false,
        }),
        lifecycle::Command::Reproduce {
            store,
            replication_id,
            ..
        } => Some(Target {
            root: store.clone(),
            study_id: replication_id.clone(),
            creates_study: true,
        }),
        _ => None,
    }
}

#[cfg(windows)]
fn listener() -> std::io::Result<impl Future<Output = ()> + Send> {
    let mut ctrl_c = tokio::signal::windows::ctrl_c()?;
    let mut ctrl_break = tokio::signal::windows::ctrl_break()?;
    Ok(async move {
        tokio::select! {
            _ = ctrl_c.recv() => (),
            _ = ctrl_break.recv() => (),
        }
    })
}

#[cfg(unix)]
fn listener() -> std::io::Result<impl Future<Output = ()> + Send> {
    use tokio::signal::unix::{signal, SignalKind};

    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => (),
            _ = terminate.recv() => (),
        }
    })
}

#[cfg(not(any(windows, unix)))]
fn listener() -> std::io::Result<impl Future<Output = ()> + Send> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "OS interruption listeners are not available on this platform",
    ))
}

pub async fn execute<F>(target: Target, execution: F) -> program::ProgramResult<serde_json::Value>
where
    F: Future<Output = program::ProgramResult<serde_json::Value>>,
{
    // Listener construction registers signals before any execution poll. Keep
    // the distinction between an unstarted command and an owned running future.
    let signal = listener()?;
    tokio::pin!(signal);
    #[cfg(debug_assertions)]
    before_execution_barrier().await?;
    tokio::pin!(execution);
    let started = AtomicBool::new(false);
    let guarded = std::future::poll_fn(|cx| {
        started.store(true, Ordering::Relaxed);
        execution.as_mut().poll(cx)
    });
    tokio::pin!(guarded);

    tokio::select! {
        biased;
        _ = &mut signal => {
            if !started.load(Ordering::Relaxed) && target.creates_study {
                // No execution poll means this invocation created nothing. Do
                // not start replication merely to cancel it, or touch a parent
                // or pre-existing colliding replication identity.
                return Ok(serde_json::json!({"schema_version":1,"study_id":target.study_id,"status":"interrupted","execution_started":false,"durable_study_created":false,"cancel_requested":false,"automatic_replay":false,"detail":"Interrupted before linked-study initialization; this invocation created or cancelled no study."}));
            }
            let persisted = program::cancel(&target.root, &target.study_id);
            let result = if started.load(Ordering::Relaxed) {
                // Even persistence failure must not drop a future owning active
                // capture. Drain its cleanup/finalization before surfacing errors.
                Some(guarded.await)
            } else {
                None
            };
            persisted?;
            let state = program::status(&target.root, &target.study_id)?;
            if state["status"] == "cancelled" {
                return state.get("report").filter(|v| v.is_object()).cloned()
                    .ok_or_else(|| "cancelled study has no authoritative report".into());
            }
            if let Some(result) = result {
                result
            } else {
                // Another existing owner may still be performing cancellation.
                // This invocation has no execution to drain and must not start it.
                Ok(serde_json::json!({"schema_version":1,"study_id":target.study_id,"status":"interrupted","execution_started":false,"cancel_requested":true,"cancellation_pending":true,"automatic_replay":false}))
            }
        }
        result = &mut guarded => result,
    }
}

#[cfg(debug_assertions)]
async fn before_execution_barrier() -> program::ProgramResult<()> {
    let Some(path) = std::env::var_os("GHOST_RESEARCH_TEST_PAUSE_AFTER_SIGNAL_REGISTRATION") else {
        return Ok(());
    };
    let ready = PathBuf::from(path);
    let release = ready.with_extension("release");
    program::bundle::write_new(&ready, b"listener registered; execution not polled")?;
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(20);
    while !release.is_file() {
        if tokio::time::Instant::now() >= deadline {
            return Err("signal registration test barrier exceeded deadline".into());
        }
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    }
    Ok(())
}
