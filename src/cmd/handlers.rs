use crate::cmd::{Cli};
use std::io::{self, Write};
use anyhow::anyhow;
use crate::wallet::Wallet;

pub fn create_wallet(cli: &Cli) -> anyhow::Result<Wallet> {
    print!("Enter the password for new wallet: ");
    io::stdout().flush()?;

    let wallet_password = rpassword::read_password()?;
    let created_wallet = Wallet::new(cli.network.to_btc_network()?,None, wallet_password.as_str());

    println!("Created wallet with id: {}", created_wallet.id);
    println!("Saving the wallet...");
    created_wallet.save()?;

    Ok(created_wallet)
}

pub fn load_wallet(cli: &Cli, wallet_id: &str) -> anyhow::Result<Wallet> {
    print!("Enter the wallet password: ");
    io::stdout().flush()?;

    let wallet_password = rpassword::read_password()?;
    let wallet: Wallet = Wallet::load(wallet_id, &wallet_password).
        map_err(|e| anyhow!("Failed to load wallet: {}", e))?;


    Ok(wallet)
}