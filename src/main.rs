mod wallet;
mod cmd;
mod network;
use clap::Parser;

use bitcoin::Network;
use wallet::Wallet;
use crate::cmd::Cli;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = cmd::Cli::parse();
    cmd::run(cli).await
}