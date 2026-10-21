use clap::{Args, Subcommand};
use ghost_ree::reconstruction::{verify, VerificationConfig, VerificationRequest, VerificationState};
use std::path::PathBuf;

#[derive(Args)]
pub struct ReconstructionArgs {
    #[command(subcommand)]
    command: ReconstructionCommand,
}
#[derive(Subcommand)]
enum ReconstructionCommand {
    /// Compare explicitly authorized local programs against separately pinned scenarios.
    Compare(Box<CompareArgs>),
    /// Export approved evidence-linked obligations as a spec for the existing ghost run builder.
    Handoff(HandoffArgs),
}
#[derive(Args)]
struct CompareArgs {
    #[arg(long)] node: PathBuf,
    #[arg(long)] protected_root: PathBuf,
    #[arg(long)] approved_obligations_sha256: String,
    #[arg(long)] evaluator_sha256: String,
    #[arg(long)] original_root: PathBuf,
    #[arg(long)] original_entry: PathBuf,
    #[arg(long)] candidate_root: PathBuf,
    #[arg(long)] candidate_entry: PathBuf,
    #[arg(long)] obligations: PathBuf,
    #[arg(long)] evaluator: PathBuf,
    #[arg(long)] evidence: PathBuf,
    #[arg(long)] work_dir: PathBuf,
    #[arg(long)] trusted_local_execution: bool,
    #[arg(long, default_value_t=30000)] deadline_ms: u64,
    #[arg(long, default_value_t=120000)] total_deadline_ms: u64,
    #[arg(long, default_value_t=65536)] stdout_bytes: usize,
    #[arg(long, default_value_t=8192)] stderr_bytes: usize,
    #[arg(long, default_value_t=128)] heap_mb: u32,
    #[arg(long, default_value_t=4096)] max_files: usize,
    #[arg(long, default_value_t=67108864)] max_source_bytes: u64,
    #[arg(long, default_value_t=64)] max_scenarios: usize,
}
#[derive(Args)]
struct HandoffArgs {
    #[arg(long)] source_root: PathBuf,
    #[arg(long)] protected_root: PathBuf,
    #[arg(long)] obligations: PathBuf,
    #[arg(long)] evidence: PathBuf,
    #[arg(long)] approved_obligations_sha256: String,
    #[arg(long)] operator_approved: bool,
    #[arg(long)] output: PathBuf,
    #[arg(long, default_value_t=4096)] max_files: usize,
    #[arg(long, default_value_t=67108864)] max_source_bytes: u64,
}

pub async fn reconstruction_command(args: ReconstructionArgs) -> anyhow::Result<()> {
    match args.command {
        ReconstructionCommand::Compare(a) => {
            let config = VerificationConfig {
                node:a.node, protected_root:a.protected_root,
                approved_obligations_sha256:a.approved_obligations_sha256, evaluator_sha256:a.evaluator_sha256,
                deadline_ms:a.deadline_ms, total_deadline_ms:a.total_deadline_ms,
                stdout_bytes:a.stdout_bytes, stderr_bytes:a.stderr_bytes, heap_mb:a.heap_mb,
                max_files:a.max_files, max_source_bytes:a.max_source_bytes, max_scenarios:a.max_scenarios,
            };
            let request=VerificationRequest {
                trusted_local_execution:a.trusted_local_execution,
                original_root:a.original_root,original_entry:a.original_entry,
                candidate_root:a.candidate_root,candidate_entry:a.candidate_entry,
                obligations:a.obligations,evaluator:a.evaluator,evidence:a.evidence,work_dir:a.work_dir,
            };
            let receipt=verify(&config,&request).await?;
            println!("{}",serde_json::to_string_pretty(&receipt)?);
            anyhow::ensure!(receipt.state==VerificationState::Passed,"comparison did not pass: {:?}; see retained receipt",receipt.state);
        }
        ReconstructionCommand::Handoff(a) => {
            let receipt=ghost_ree::handoff::export_handoff(&ghost_ree::handoff::HandoffInput {
                operator_approved:a.operator_approved,approved_obligations_sha256:a.approved_obligations_sha256,
                source_root:a.source_root,protected_root:a.protected_root,obligations:a.obligations,
                evidence:a.evidence,output_dir:a.output,max_files:a.max_files,max_source_bytes:a.max_source_bytes,
            })?;
            println!("{}",serde_json::to_string_pretty(&receipt)?);
        }
    }
    Ok(())
}
