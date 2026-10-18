use clap::{Parser, Subcommand};
mod interrupt;
mod lifecycle;
use ghost_research::contracts::{CandidateConfig, StudyPlan};
use ghost_research::parse_strict;
use std::io::Read;
use std::path::PathBuf;

const MAX_MANIFEST_BYTES: usize = 1024 * 1024;

#[derive(Parser)]
#[command(
    name = "ghost-research",
    version,
    about = "Offline research validation and CPU pilot; initial substrate slice"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(flatten)]
    Lifecycle(lifecycle::Command),
    /// Execute a bounded synthetic CPU pilot, never authorize adoption.
    Pilot {
        #[arg(long)]
        benchmark_root: PathBuf,
        #[arg(long)]
        python: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        allow_trusted_local: bool,
    },
    /// Validate a study without creating run state or executing workloads.
    Check {
        #[arg(long)]
        manifest: PathBuf,
    },
    /// Validate a non-executable context-selection candidate configuration.
    CheckCandidate {
        #[arg(long)]
        config: PathBuf,
    },
    /// Report implemented boundaries, not future roadmap capabilities.
    Capabilities,
}

fn bounded_read(
    path: &std::path::Path,
) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let file = std::fs::File::open(path)?;
    if file.metadata()?.len() > MAX_MANIFEST_BYTES as u64 {
        return Err("manifest exceeds one MiB limit".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_MANIFEST_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err("manifest exceeds one MiB limit".into());
    }
    Ok(bytes)
}

async fn execute(cli: Cli) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
    match cli.command {
        Command::Lifecycle(command) => lifecycle::execute(command).await,
        Command::Pilot {
            benchmark_root,
            python,
            output,
            allow_trusted_local,
        } => {
            ghost_research::pilot::run_pilot(ghost_research::pilot::PilotOptions {
                benchmark_root,
                python,
                output,
                allow_trusted_local,
            })
            .await
        }
        Command::Check { manifest } => {
            let study: StudyPlan = parse_strict(&bounded_read(&manifest)?, MAX_MANIFEST_BYTES)?;
            study.validate()?;
            Ok(
                serde_json::json!({"valid":true,"study_id":study.study_id,"schema_version":study.schema_version,"evidence_kind":study.evidence_kind,"executed":false}),
            )
        }
        Command::CheckCandidate { config } => {
            let candidate: CandidateConfig =
                parse_strict(&bounded_read(&config)?, MAX_MANIFEST_BYTES)?;
            candidate.validate()?;
            Ok(serde_json::json!({"valid":true,"candidate":candidate,"executed":false}))
        }
        Command::Capabilities => Ok(serde_json::json!({
            "schema_version":1,
            "milestone":"trusted_local_config_campaign",
            "strict_contract_validation":true,
            "candidate_kind":"config_only",
            "autonomous_model_research":false,
            "confirmation_registry":true,
            "full_m0_accepted":false,
            "hostile_code_isolation":false,
            "automatic_adoption":false,
            "network_or_model_calls":true,
            "model_transport":{"scope":"explicit_opt_in_ipv4_loopback","default_enabled":false,"real_model_qualified":false},
            "default_workflow_requires_model_or_network":false
        })),
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let execution_requested = matches!(
        &cli.command,
        Command::Lifecycle(lifecycle::Command::Run { .. } | lifecycle::Command::Reproduce { .. })
    );
    let cancellation_target = match &cli.command {
        Command::Lifecycle(command) => interrupt::target(command),
        _ => None,
    };
    let execution = Box::pin(execute(cli));
    let result = match cancellation_target {
        Some(target) => interrupt::execute(target, execution).await,
        None => execution.await,
    };
    match result {
        Ok(result) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&result).expect("JSON serialization")
            );
            if execution_requested {
                match result.get("status").and_then(|v| v.as_str()) {
                    Some("cancelled" | "interrupted" | "blocked_unknown_effect") => {
                        std::process::exit(3)
                    }
                    Some("failed") => std::process::exit(4),
                    _ => (),
                }
            }
        }
        Err(error) => {
            eprintln!(
                "{}",
                serde_json::json!({"valid":false,"error":error.to_string()})
            );
            std::process::exit(2);
        }
    }
}
