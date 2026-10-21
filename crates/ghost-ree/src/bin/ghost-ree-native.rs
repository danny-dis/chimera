use clap::Parser;
use ghost_ree::native::{inspect_native, NativeEngine, NativeOperation, NativeQuery};
use ghost_ree::{Config, Request};
use std::path::PathBuf;

/// Trusted-local Ghidra analysis of native x86/x64 PE files. Never launches targets.
#[derive(Parser)]
#[command(name = "ghost-ree-native", version, about)]
struct Args {
    #[arg(long, value_enum)]
    operation: NativeOperation,
    #[arg(long, allow_hyphen_values = true, default_value = "")]
    selector: String,
    /// Explicit positive byte count, accepted only by read-bytes.
    #[arg(long)]
    length: Option<u32>,
    #[arg(long)]
    node: PathBuf,
    #[arg(long)]
    rea: PathBuf,
    #[arg(long)]
    ghidra: PathBuf,
    #[arg(long)]
    java_home: PathBuf,
    #[arg(long)]
    allowed_root: PathBuf,
    #[arg(long)]
    target: PathBuf,
    #[arg(long)]
    output: PathBuf,
    #[arg(long)]
    trusted_local: bool,
    #[arg(long)]
    allow_engine_execution: bool,
    #[arg(long)]
    allow_loopback_ipc: bool,
    #[arg(long, default_value_t = 300000)]
    deadline_ms: u64,
    #[arg(long, default_value_t = 512)]
    jvm_heap_mb: u32,
    #[arg(long, default_value_t = 8388608)]
    stdout_bytes: usize,
    #[arg(long, default_value_t = 1048576)]
    stderr_bytes: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let config = Config {
        node: args.node,
        dispatcher: args.rea,
        expected_version: "6.4.0".into(),
        deadline_ms: args.deadline_ms,
        stdout_bytes: args.stdout_bytes,
        stderr_bytes: args.stderr_bytes,
        heap_mb: 256,
        max_files: 4096,
        max_input_bytes: 67108864,
    };
    let request = Request {
        allowed_root: args.allowed_root,
        target: args.target,
        output: args.output,
        trusted_local: args.trusted_local,
    };
    let engine = NativeEngine {
        ghidra: args.ghidra,
        java_home: args.java_home,
        heap_mb: args.jvm_heap_mb,
        allow_execution: args.allow_engine_execution,
        allow_loopback: args.allow_loopback_ipc,
    };
    let query = NativeQuery {
        operation: args.operation,
        selector: args.selector,
        length: args.length,
    };
    let report = inspect_native(&config, &request, &query, &engine).await?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
