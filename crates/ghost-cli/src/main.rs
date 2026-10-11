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

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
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
enum JobCommands {
    /// Create a new job
    Create {
        /// Job type (analyze, generate, modify, verify, repair, transform, maintain)
        #[arg(short, long, default_value = "analyze")]
        r#type: String,
        /// Human-readable description
        #[arg(short, long)]
        description: Option<String>,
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
    let api = ApiClient::new(resolve_base_url(cli.server.as_deref()));

    match cli.command {
        Commands::Health => {
            let body = api.health().await?;
            println!("{}", serde_json::to_string_pretty(&body)?);
        }
        Commands::Job { action } => match action {
            JobCommands::Create { r#type, description } => {
                let body = api.create_job(&r#type, description.as_deref()).await?;
                println!("{}", serde_json::to_string_pretty(&body)?);
            }
            JobCommands::Get { id } => {
                let body = api.get_job(&id).await?;
                println!("{}", serde_json::to_string_pretty(&body)?);
            }
            JobCommands::List => {
                let body = api.list_jobs().await?;
                println!("{}", serde_json::to_string_pretty(&body)?);
            }
            JobCommands::Cancel { id } => {
                let body = api.cancel_job(&id).await?;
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
