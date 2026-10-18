use clap::Subcommand;
use ghost_research::program::{self, bundle::InitOptions, RunOptions};
use std::path::PathBuf;
#[derive(Subcommand)]
pub enum Command {
    /// Capture an immutable, fixture-scoped study without executing it.
    Init {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        study_id: String,
        #[arg(long)]
        benchmark_root: PathBuf,
        #[arg(long)]
        python: PathBuf,
        #[arg(long)]
        exploration_root: Option<PathBuf>,
        #[arg(long)]
        confirmation_root: Option<PathBuf>,
        /// Opt in to bounded loopback model proposals using a frozen JSON policy.
        #[arg(long)]
        proposer_config: Option<PathBuf>,
        /// Opt in to scoped Propose-Probe-Compose over registered context configuration.
        #[arg(long, requires = "proposer_config")]
        harness_policy: Option<PathBuf>,
    },
    /// Execute a fresh campaign; interrupted attempts are never silently replayed.
    Run {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        study_id: String,
        #[arg(long)]
        allow_trusted_local: bool,
    },
    /// Read authoritative study history, including failures and unknown effects.
    Status {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        study_id: String,
    },
    /// Persist cancellation; a running controller observes it and stops its child.
    Cancel {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        study_id: String,
    },
    /// Execute a separately acknowledged linked replication, preserving the original.
    Reproduce {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        study_id: String,
        #[arg(long)]
        replication_id: String,
        #[arg(long)]
        allow_trusted_local: bool,
    },
    /// Export a bounded sanitized report without restricted raw artifacts.
    Export {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        study_id: String,
        #[arg(long)]
        output: PathBuf,
    },
}
pub async fn execute(command: Command) -> program::ProgramResult<serde_json::Value> {
    match command {
        Command::Init {
            store,
            study_id,
            benchmark_root,
            python,
            exploration_root,
            confirmation_root,
            proposer_config,
            harness_policy,
        } => {
            let options = InitOptions {
                store,
                study_id,
                benchmark_root,
                python,
                exploration_root,
                confirmation_root,
            };
            if let Some(path) = proposer_config {
                let policy = ghost_research::parse_strict(&program::bundle::read(&path)?, 4096)?;
                if let Some(path) = harness_policy {
                    let harness =
                        ghost_research::parse_strict(&program::bundle::read(&path)?, 4096)?;
                    program::bundle::init_harness(options, policy, harness)
                } else {
                    program::bundle::init_adaptive(options, policy)
                }
            } else {
                program::bundle::init(options)
            }
        }
        Command::Run {
            store,
            study_id,
            allow_trusted_local,
        } => {
            program::run(RunOptions {
                store,
                study_id,
                allow_trusted_local,
            })
            .await
        }
        Command::Status { store, study_id } => program::status(&store, &study_id),
        Command::Cancel { store, study_id } => program::cancel(&store, &study_id),
        Command::Reproduce {
            store,
            study_id,
            replication_id,
            allow_trusted_local,
        } => program::reproduce(&store, &study_id, &replication_id, allow_trusted_local).await,
        Command::Export {
            store,
            study_id,
            output,
        } => program::export(&store, &study_id, &output),
    }
}
