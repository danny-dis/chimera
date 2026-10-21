use clap::{Args, Subcommand};
use ghost_core::ids::JobId;
use ghost_ree::factory::{inspect_in_factory, verify_investigation, FactoryRequest};
use ghost_ree::Config;
use std::path::PathBuf;
#[path = "ree_reconstruction.rs"]
mod ree_reconstruction;

#[derive(Subcommand)]
pub enum ReeCommands {
    /// Export an approved reconstruction task or independently compare local programs.
    Reconstruction(ree_reconstruction::ReconstructionArgs),
    /// Inspect the pinned inventory; catalog availability is not qualification.
    Capabilities {
        #[arg(long)]
        operation: Option<String>,
    },
    /// Inspect an authorized trusted-local JavaScript directory; not a sandbox or reconstruction.
    Inspect(InspectArgs),
    /// Trace, view or compare retained verified evidence without executing target code.
    Workflow(WorkflowArgs),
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

#[derive(Args)]
pub struct WorkflowArgs {
    #[arg(value_enum)]
    kind: ghost_ree::workflows::Workflow,
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long, required = true, num_args = 1..=2)]
    investigation: Vec<JobId>,
    /// JSON query file, no caller-provided evidence fields.
    #[arg(long)]
    query: PathBuf,
    /// Fresh out-of-line workflow evidence directory.
    #[arg(long)]
    output: PathBuf,
    #[arg(long)]
    node: PathBuf,
    #[arg(long)]
    rea: PathBuf,
    #[arg(long)]
    trusted_local: bool,
    #[arg(long, default_value_t = 60000)]
    deadline_ms: u64,
    #[arg(long, default_value_t = 8388608)]
    stdout_bytes: usize,
    #[arg(long, default_value_t = 1048576)]
    stderr_bytes: usize,
    #[arg(long, default_value_t = 256)]
    heap_mb: u32,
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
        ReeCommands::Reconstruction(args) => return ree_reconstruction::reconstruction_command(args).await,
        ReeCommands::Capabilities { operation } => {
            let catalog = ghost_ree::parity::catalog()?;
            if let Some(name) = operation {
                let item = catalog.operations.iter().find(|item| item.name == name).ok_or_else(||anyhow::anyhow!("operation not in pinned inventory: {name}"))?;
                println!("{}",serde_json::to_string_pretty(item)?);
            } else {
                println!("{}",serde_json::to_string_pretty(&serde_json::json!({
                    "counts":catalog.counts,"source_reconciliation":catalog.source_reconciliation,
                    "operations":catalog.operations.iter().map(|o|serde_json::json!({"name":o.name,"cli_commands":o.cli_commands,"mcp_only":o.mcp_only,"qualified":o.qualified,"effects":o.effects})).collect::<Vec<_>>(),
                    "parity_qualified":false,"note":"Inventory, not an execution endpoint. Specialist profiles require separate authorization and qualification."
                }))?);
            }
            return Ok(());
        },
        ReeCommands::Workflow(args) => {
            use std::io::Read;
            let mut bytes = Vec::new();
            std::fs::File::open(&args.query)?.take(65537).read_to_end(&mut bytes)?;
            anyhow::ensure!(bytes.len() <= 65536, "query exceeds 64 KiB");
            let request = ghost_ree::workflows::WorkflowRequest {
                repo: args.repo, investigations: args.investigation, workflow: args.kind,
                query: serde_json::from_slice(&bytes)?, output: args.output,
                trusted_local: args.trusted_local,
            };
            let config = Config { node: args.node, dispatcher: args.rea, expected_version: "6.4.0".into(), deadline_ms: args.deadline_ms, stdout_bytes: args.stdout_bytes, stderr_bytes: args.stderr_bytes, heap_mb: args.heap_mb, max_files:4096, max_input_bytes:67108864 };
            let cancel = cancellation_signal()?;
            let report = tokio::select! {
                result = ghost_ree::workflows::run_workflow(&config, &request) => result?,
                _ = cancel => anyhow::bail!("workflow cancelled; any started receipt remains unresolved, not successful"),
            };
            println!("{}", serde_json::to_string_pretty(&report)?);
            return Ok(());
        },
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
