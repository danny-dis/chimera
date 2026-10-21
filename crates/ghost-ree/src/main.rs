use clap::Parser;
use ghost_ree::{inspect, Config, Request};
use std::path::PathBuf;

/// Optional REA-backed static inspection. Trusted local directories only; not a sandbox.
#[derive(Parser)]
#[command(name = "ghost-ree", version, about)]
struct Args {
    #[arg(long)]
    node: PathBuf,
    #[arg(long)]
    rea: PathBuf,
    #[arg(long)]
    allowed_root: PathBuf,
    #[arg(long)]
    target: PathBuf,
    /// New evidence directory whose parent already exists; must be outside target.
    #[arg(long)]
    output: PathBuf,
    /// Acknowledge authorization and trusted-local execution without strong sandboxing.
    #[arg(long)]
    trusted_local: bool,
    #[arg(long, default_value = "6.4.0")]
    expected_version: String,
    /// Per-process deadline (each readiness probe and the analysis).
    #[arg(long, default_value_t = 60000)]
    deadline_ms: u64,
    #[arg(long, default_value_t = 8388608)]
    stdout_bytes: usize,
    #[arg(long, default_value_t = 1048576)]
    stderr_bytes: usize,
    /// V8 heap per Node process; not a total RSS limit.
    #[arg(long, default_value_t = 256)]
    heap_mb: u32,
    #[arg(long, default_value_t = 4096)]
    max_files: usize,
    #[arg(long, default_value_t = 67108864)]
    max_input_bytes: u64,
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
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
    let request = Request {
        allowed_root: args.allowed_root,
        target: args.target,
        output: args.output,
        trusted_local: args.trusted_local,
    };
    let report = inspect(&config, &request).await?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
