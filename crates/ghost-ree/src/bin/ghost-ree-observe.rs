//! Separate opt-in runtime observation CLI; never approves a reconstruction.
use clap::Parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = ghost_ree::observation::ObservationConfig::parse();
    let receipt = ghost_ree::observation::observe(&config).await?;
    println!("{}", serde_json::to_string_pretty(&receipt)?);
    anyhow::ensure!(
        receipt.state == "complete",
        "observation capture failed; see retained receipt"
    );
    Ok(())
}
