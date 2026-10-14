use clap::{Args, Subcommand};
use ghost_core::ids::JobId;
use ghost_ree::factory::{inspect_in_factory, verify_investigation, FactoryRequest};
use ghost_ree::Config;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum ReeCommands {
    /// Inspect an authorized trusted-local JavaScript directory; not a sandbox or reconstruction.
    Inspect(InspectArgs),
    /// Reopen and hash-check a terminal investigation without rerunning its provider.
    Verify {
        /// Full investigation UUID (no prefix guessing).
        id: JobId,
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
}

#[derive(Args)]
pub struct InspectArgs {
    /// Factory record root. .ghost/runs must be outside target.
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long)]
    node: PathBuf,
    #[arg(long)]
    rea: PathBuf,
    #[arg(long)]
    allowed_root: PathBuf,
    #[arg(long)]
    target: PathBuf,
    /// Acknowledge authorization and trusted-local execution without strong sandboxing.
    #[arg(long)]
    trusted_local: bool,
    #[arg(long, default_value = "6.4.0")]
    expected_version: String,
    /// Per-process deadline, including each readiness probe.
    #[arg(long, default_value_t = 60000)]
    deadline_ms: u64,
    #[arg(long, default_value_t = 8388608)]
    stdout_bytes: usize,
    #[arg(long, default_value_t = 1048576)]
    stderr_bytes: usize,
    /// V8 heap; not a total RSS limit.
    #[arg(long, default_value_t = 256)]
    heap_mb: u32,
    #[arg(long, default_value_t = 4096)]
    max_files: usize,
    #[arg(long, default_value_t = 67108864)]
    max_input_bytes: u64,
}

// Registration is synchronous and fail-closed, before provider invocation.
fn cancellation_signal() -> anyhow::Result<ghost_ree::factory::Cancellation> {
    #[cfg(windows)]
    let mut signal = tokio::signal::windows::ctrl_c()?;
    #[cfg(unix)]
    let mut signal = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
    Ok(Box::pin(async move {
        if signal.recv().await.is_none() {
            std::future::pending::<()>().await;
        }
    }))
}

pub async fn ree_command(command: ReeCommands) -> anyhow::Result<()> {
    let receipt = match command {
        ReeCommands::Verify { id, repo } => verify_investigation(&repo, id)?,
        ReeCommands::Inspect(args) => {
            let config = Config {
                node: args.node,
                dispatcher: args.rea,
                expected_version: args.expected_version,
                deadline_ms: args.deadline_ms,
                stdout_bytes: args.stdout_bytes,
                stderr_bytes: args.stderr_bytes,
                heap_mb: args.heap_mb,
                max_files: args.max_files,
                max_input_bytes: args.max_input_bytes,
            };
            let request = FactoryRequest {
                repo: args.repo,
                allowed_root: args.allowed_root,
                target: args.target,
                trusted_local: args.trusted_local,
            };
            let cancel = cancellation_signal()?;
            inspect_in_factory(&config, &request, cancel).await?
        }
    };
    println!("{}", serde_json::to_string_pretty(&receipt)?);
    Ok(())
}
