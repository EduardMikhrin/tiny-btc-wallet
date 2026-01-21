use crate::cmd::{Cli};
use std::io::{self, Write};
use anyhow::anyhow;
use crate::wallet::Wallet;
use crate::network;
use anyhow::{Result};

pub fn create_wallet(cli: &Cli) -> anyhow::Result<Wallet> {
    print!("Enter the password for new wallet: ");
    io::stdout().flush()?;

    let wallet_password = rpassword::read_password()?;
    let network_client = load_client(cli)?;
    io::stdout().flush().ok();


    let created_wallet = Wallet::new(cli.network,None, wallet_password.as_str(),network_client);

    println!("Created wallet with id: {}", created_wallet.id);
    println!("Saving the wallet...");
    created_wallet.save()?;

    Ok(created_wallet)
}

pub fn load_wallet(cli: &Cli, wallet_id: &str) -> anyhow::Result<Wallet> {
    print!("Enter the wallet password: ");
    io::stdout().flush()?;

    let network_client = load_client(cli)?;
    let wallet_password = rpassword::read_password()?;
    io::stdout().flush().ok();
    let wallet: Wallet = Wallet::load(wallet_id, &wallet_password,network_client,cli.network.to_btc_network()).
        map_err(|e| anyhow!("Failed to load wallet: {}", e))?;


    Ok(wallet)
}

fn load_client(cli: &Cli) -> Result<Box<dyn network::client::ChainClient>> {
    let network_config = network::config::NetworkConfig::load(
        cli.network,
        Option::from(cli.rpc_user.as_str()),
        Option::from(cli.rpc_password.as_str()),)?;

    let network_client = network::client::new_chain_client(&network_config)?;
    Ok(network_client)
}