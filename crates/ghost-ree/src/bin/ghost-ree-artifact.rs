use clap::Parser;
use ghost_ree::artifact::{inspect_artifact, ArtifactOperation};
use ghost_ree::{Config, Request};
use std::path::PathBuf;

/// Static local artifact/package, PE resources and managed metadata inspection.
/// No target execution, model call, decompiler installation or sandbox claim.
#[derive(Parser)]
#[command(name = "ghost-ree-artifact", version, about)]
struct Args {
    #[arg(long, value_enum)]
    operation: ArtifactOperation,
    #[arg(long)]
    node: PathBuf,
    #[arg(long)]
    rea: PathBuf,
    #[arg(long)]
    allowed_root: PathBuf,
    #[arg(long)]
    target: PathBuf,
    #[arg(long)]
    output: PathBuf,
    #[arg(long)]
    trusted_local: bool,
    #[arg(long, default_value = "6.4.0")]
    expected_version: String,
    #[arg(long, default_value_t = 60000)]
    deadline_ms: u64,
    #[arg(long, default_value_t = 8388608)]
    stdout_bytes: usize,
    #[arg(long, default_value_t = 1048576)]
    stderr_bytes: usize,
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
    let report = inspect_artifact(&config, &request, args.operation).await?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
