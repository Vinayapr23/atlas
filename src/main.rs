mod gossip;
mod quic;
mod oracle;

use colored::*;
use chrono::Local;
use solana_sdk::signature::read_keypair_file;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,solana_metrics=off")),
        )
        .init();

    println!("{}", "\n=== ATLAS: DECENTRALIZED NETWORK ORACLE ===".bold().bright_blue());

    let observer_key = Arc::new(
        read_keypair_file("observer-keypair.json")
            .expect("Observer keypair not found. Run 'solana-keygen new -o observer-keypair.json' first."),
    );

    println!("{} Initializing Gossip Discovery (Devnet)...", "INFO".green());

    let validators = gossip::crawl_cluster().await?;
    println!(
        "{} Discovered {} validators via Gossip.",
        "SUCCESS".green(),
        validators.len()
    );

    println!(
        "\n{:<44} | {:<20} | {:<10}",
        "VALIDATOR IDENTITY", "TPU ADDRESS", "LATENCY"
    );
    println!("{}", "-".repeat(80));

    for val in validators.iter().take(10) {
        match quic::probe_node(val.tpu_addr).await {
            Ok(latency) => {
                let lat_str = if latency < 50 {
                    format!("{}ms", latency).green()
                } else if latency < 150 {
                    format!("{}ms", latency).yellow()
                } else {
                    format!("{}ms", latency).red()
                };

                println!("{:<44} | {:<20} | {:<10}", val.pubkey, val.tpu_addr, lat_str);

                if let Err(e) = oracle::submit_to_atlas(val.pubkey, latency, &observer_key).await {
                    eprintln!("   {} Failed to attest: {:?}", "ERR".red(), e);
                }
            }
            Err(_) => {
                println!(
                    "{:<44} | {:<20} | {}",
                    val.pubkey,
                    val.tpu_addr,
                    "TIMEOUT".red()
                );
            }
        }
    }

    println!(
        "\n{} Atlas Devnet Scan Complete at {}.",
        "INFO".green(),
        Local::now().format("%H:%M:%S")
    );
    Ok(())
}