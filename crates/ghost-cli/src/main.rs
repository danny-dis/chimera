// src/main.rs - Ghost CLI

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ghost", version = "0.1.0", about = "Ghost Factory CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Check the health of Ghost Factory server,
    Health,
    /// Create a new job,
    Job {
        #[command(subcommand)]
        action: JobCommands,
    },
}

#[derive(Subcommand)]
enum JobCommands {
    /// Create a new job,
    Create {
        /// Job type (analyze, generate, modify, verify, repair, transform, maintain),
        #[arg(short, long, default_value = "analyze")]
        r#type: String,
    },
    /// Get job status,
    Get {
        /// Job ID,
        id: String,
    },
    /// Cancel a job,
    Cancel {
        /// Job ID,
        id: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Health => {
            println!("Checking Ghost Factory server health...");
            // TODO: Make HTTP request to server,
            println!("Server is healthy (placeholder)");
        }
        Commands::Job { action } => match action {
            JobCommands::Create { r#type } => {
                println!("Creating job of type: {}", r#type);
                // TODO: Make HTTP request to create job,
                println!("Job created (placeholder)");
            }
            JobCommands::Get { id } => {
                println!("Getting job: {}", id);
                // TODO: Make HTTP request to get job,
                println!("Job status: unknown (placeholder)");
            }
            JobCommands::Cancel { id } => {
                println!("Cancelling job: {}", id);
                // TODO: Make HTTP request to cancel job,
                println!("Job cancelled (placeholder)");
            }
        },
    }

    Ok(())
}
