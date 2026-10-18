use crate::bridge::RuntimeBridge;
use clap::{Args, Subcommand};
use ghost_core::{
    error::{Error, Result},
    worker::RuntimeId,
};
use ghost_engine::workflow::{self, Plan, RunOptions, WorkflowState};
use std::{collections::HashMap, path::PathBuf, sync::Arc};

#[derive(Subcommand)]
pub enum WorkflowCommand {
    /// Execute a frozen app plan or resume only from durable accepted checkpoints
    Run(WorkflowArgs),
    /// Validate recorded acceptance and print an exact local review packet; no execution
    Review {
        #[arg(long)]
        plan: PathBuf,
        #[arg(long)]
        repo: PathBuf,
        #[arg(long)]
        state_dir: PathBuf,
    },
    /// Read durable workflow state without executing anything
    Status {
        #[arg(long)]
        state_dir: PathBuf,
    },
    /// Close uncertain work after explicitly inspecting/containing its effects
    Abort {
        #[arg(long)]
        repo: PathBuf,
        #[arg(long)]
        state_dir: PathBuf,
        #[arg(long)]
        reason: String,
        #[arg(long)]
        acknowledge_effects_contained: bool,
    },
}

#[derive(Args)]
pub struct WorkflowArgs {
    #[arg(long)]
    plan: PathBuf,
    #[arg(long)]
    repo: PathBuf,
    /// Durable evidence directory outside the target repository
    #[arg(long)]
    state_dir: PathBuf,
    /// Approved native executable/interpreter; no discovery-based selection
    #[arg(long)]
    worker_program: PathBuf,
    #[arg(long = "worker-arg")]
    worker_args: Vec<String>,
    /// Workers/checks have host access; this is NOT a security sandbox
    #[arg(long)]
    allow_trusted_local: bool,
    #[arg(long, default_value_t = 600, value_parser = clap::value_parser!(u64).range(1..=3600))]
    worker_timeout_secs: u64,
    /// Maximum isolated builders (1 or 2); integration remains serial
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=2))]
    max_workers: u8,
    /// Stop after one accepted wave, leaving a safely resumable checkpoint
    #[arg(long)]
    step: bool,
}

pub async fn command(action: WorkflowCommand) -> Result<()> {
    match action {
        WorkflowCommand::Review {
            plan,
            repo,
            state_dir,
        } => {
            let packet = workflow::review(&Plan::load(&plan)?, &repo, &state_dir).await?;
            println!("{}", serde_json::to_string_pretty(&packet)?);
        }
        WorkflowCommand::Status { state_dir } => {
            let state: WorkflowState =
                serde_json::from_slice(&std::fs::read(state_dir.join("state.json"))?)?;
            println!("{}", serde_json::to_string_pretty(&state)?);
        }
        WorkflowCommand::Abort {
            repo,
            state_dir,
            reason,
            acknowledge_effects_contained,
        } => {
            if !acknowledge_effects_contained {
                return Err(Error::Configuration("--acknowledge-effects-contained is required after inspecting/stopping uncertain work; abort does not undo effects".into()));
            }
            workflow::abort(&repo, &state_dir, &reason).await?;
            println!("{{\"aborted\":true,\"accepted\":false}}");
        }
        WorkflowCommand::Run(args) => {
            if !args.allow_trusted_local {
                return Err(Error::Configuration(
                    "--allow-trusted-local is required; workers and checks have host access".into(),
                ));
            }
            if !args.worker_program.is_absolute() || !args.worker_program.is_file() {
                return Err(Error::Configuration(
                    "--worker-program must be an approved absolute executable/interpreter file"
                        .into(),
                ));
            }
            let program = args
                .worker_program
                .canonicalize()?
                .to_string_lossy()
                .into_owned();
            let mut registry = HashMap::new();
            registry.insert("workflow".into(), (program, args.worker_args));
            let worker = Arc::new(RuntimeBridge {
                runtime: ghost_runtime::worker::CustomRuntime::new(registry),
                wall_clock_secs: args.worker_timeout_secs,
            });
            let plan = Plan::load(&args.plan)?;
            let options = RunOptions {
                repo: args.repo,
                state_dir: args.state_dir,
                runtime: RuntimeId::Custom("workflow".into()),
            };
            let state = if args.step {
                workflow::step_with_limit(&plan, &options, worker, usize::from(args.max_workers))
                    .await?
            } else {
                workflow::execute_with_limit(&plan, &options, worker, usize::from(args.max_workers))
                    .await?
            };
            println!("{}", serde_json::to_string_pretty(&state)?);
        }
    }
    Ok(())
}
