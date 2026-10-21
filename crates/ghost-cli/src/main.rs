// src/main.rs - Ghost CLI

use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod bridge;
mod client;
mod commands;

use client::{resolve_base_url, ApiClient};

#[derive(Parser)]
#[command(name = "ghost", version = "0.1.0", about = "Ghost Factory CLI")]
struct Cli {
    /// Base URL of the Ghost Factory server
    #[arg(long, global = true, env = "GHOST_SERVER_URL")]
    server: Option<String>,

    /// Bearer token for the configured server (never printed)
    #[arg(long, global = true, env = "GHOST_API_TOKEN")]
    token: Option<String>,

    /// Total HTTP request deadline in seconds
    #[arg(long, global = true, env = "GHOST_HTTP_TIMEOUT_SECS", default_value_t = 30, value_parser = clap::value_parser!(u64).range(1..=3600))]
    timeout_secs: u64,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Durable dependency-aware app execution through the existing slice runner
    Workflow {
        #[command(subcommand)]
        action: commands::workflow::WorkflowCommand,
    },
    /// Inventory known coding CLIs locally, without executing or qualifying them
    Workers {
        #[command(subcommand)]
        action: WorkerCommands,
    },
    /// Trusted-local static investigation and retained evidence verification (no server dispatch)
    Ree {
        #[command(subcommand)]
        action: commands::ree::ReeCommands,
    },
    /// Check the health of Ghost Factory server
    Health,
    /// Job management
    Job {
        #[command(subcommand)]
        action: JobCommands,
    },
    /// Check a spec without creating a run or invoking a worker
    Check {
        #[arg(short, long)]
        spec: PathBuf,
    },
    /// Run trusted-local execution: spec → worktree → worker → verification → evidence
    Run(commands::run::RunArgs),
    /// List runs
    Status {
        #[arg(short, long, default_value = ".")]
        repo: PathBuf,
    },
    /// Show a run's event timeline
    Show {
        id: String,
        #[arg(short, long, default_value = ".")]
        repo: PathBuf,
    },
}

#[derive(Subcommand)]
enum WorkerCommands {
    /// List known coding CLI candidates as JSON; all remain unprobed
    List {
        /// Absolute approved directories; when supplied, replace PATH/default roots
        #[arg(long = "search-dir")]
        search_dirs: Vec<PathBuf>,
    },
    /// Explicit trusted-local custom-protocol conformance; does not qualify readiness
    Probe {
        /// Required consent to execute this exact trusted program and arguments
        #[arg(long)]
        allow_execution: bool,
        #[arg(long)]
        worker_program: PathBuf,
        /// Repeat for each argument; use --worker-arg=--flag for a leading hyphen
        #[arg(long = "worker-arg")]
        worker_args: Vec<String>,
        /// Existing absolute local directory for a unique retained disposable workspace
        #[arg(long)]
        probe_root: PathBuf,
        #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u64).range(1..=300))]
        deadline_secs: u64,
    },
}

#[derive(Subcommand)]
enum JobCommands {
    /// Create a new job
    Create {
        /// Job type (analyze, generate, modify, verify, repair, transform, maintain)
        #[arg(short, long, default_value = "analyze")]
        r#type: String,
        /// Human-readable description
        #[arg(short, long)]
        description: Option<String>,
        /// JSON file containing trusted-local execution input
        #[arg(long)]
        input: Option<PathBuf>,
    },
    /// Get job status
    Get {
        /// Job ID
        id: String,
    },
    /// List all jobs
    List,
    /// Cancel a job
    Cancel {
        /// Job ID
        id: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    // Local commands must not construct an HTTP client or require server settings.
    let api = || {
        ApiClient::with_options(
            resolve_base_url(cli.server.as_deref()),
            cli.token.clone(),
            std::time::Duration::from_secs(cli.timeout_secs),
        )
    };

    match cli.command {
        Commands::Workflow { action } => commands::workflow::command(action).await?,
        Commands::Workers {
            action: WorkerCommands::List { search_dirs },
        } => {
            let inventory = ghost_runtime::worker::discovery::inventory(&search_dirs)?;
            println!("{}", serde_json::to_string_pretty(&inventory)?);
        }
        Commands::Workers {
            action:
                WorkerCommands::Probe {
                    allow_execution,
                    worker_program,
                    worker_args,
                    probe_root,
                    deadline_secs,
                },
        } => {
            let report = ghost_runtime::worker::probe::probe_custom_worker(
                ghost_runtime::worker::probe::ProbeOptions {
                    allow_execution,
                    program: worker_program,
                    args: worker_args,
                    root: probe_root,
                    deadline_secs,
                },
            )
            .await?;
            println!("{}", serde_json::to_string_pretty(&report)?);
            if !report.conformance_passed {
                anyhow::bail!(
                    "custom-protocol probe blocked: {}",
                    report.failure.unwrap_or("unknown")
                );
            }
        }
        Commands::Ree { action } => commands::ree::ree_command(action).await?,
        Commands::Health => {
            let body = api()?.health().await?;
            println!("{}", serde_json::to_string_pretty(&body)?);
        }
        Commands::Job { action } => match action {
            JobCommands::Create {
                r#type,
                description,
                input,
            } => {
                let body = match input {
                    Some(path) => {
                        let input = serde_json::from_str(&std::fs::read_to_string(path)?)?;
                        api()?
                            .create_job_with_input(&r#type, description.as_deref(), input)
                            .await?
                    }
                    None => api()?.create_job(&r#type, description.as_deref()).await?,
                };
                println!("{}", serde_json::to_string_pretty(&body)?);
            }
            JobCommands::Get { id } => {
                let body = api()?.get_job(&id).await?;
                println!("{}", serde_json::to_string_pretty(&body)?);
            }
            JobCommands::List => {
                let body = api()?.list_jobs().await?;
                println!("{}", serde_json::to_string_pretty(&body)?);
            }
            JobCommands::Cancel { id } => {
                let body = api()?.cancel_job(&id).await?;
                println!("{}", serde_json::to_string_pretty(&body)?);
            }
        },
        Commands::Check { spec } => {
            commands::check::check_command(&spec)?;
        }
        Commands::Run(args) => {
            commands::run::run_command(args).await?;
        }
        Commands::Status { repo } => {
            commands::status::status_command(commands::status::StatusArgs { repo }).await?;
        }
        Commands::Show { id, repo } => {
            commands::show::show_command(commands::show::ShowArgs { id, repo }).await?;
        }
    }

    Ok(())
}
