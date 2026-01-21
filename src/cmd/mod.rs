mod handlers;

use anyhow::Result;
use clap::{Parser, Subcommand};
use crate::network;
use crate::wallet::Wallet;
use std::io::{self, Write};
use std::ops::DerefMut;

#[derive(Debug, Parser)]
#[command(name = "tiny-btc-wallet")]
pub struct Cli {
    #[arg(short, long, default_value = "/.", global = true)]
    pub wallet_dir_path: String,

    #[arg(short, long, global = true, value_enum, default_value_t = network::NetArg::Testnet)]
    pub network: network::NetArg,

    #[arg(long, global = true, value_enum, default_value="user")]
    pub rpc_user: String,

    #[arg(long, global = true, value_enum, default_value="password")]
    pub rpc_password: String,

}

#[derive(Debug, Subcommand)]
pub enum Commands {
    CreateWallet,
    Load {
        #[arg(long, default_value = "default")]
        wallet_id: String,
    },
    Info,
    Address,
    Balance,
    Exit,
}

#[derive(Parser)]
struct ReplCmd {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Debug, Default)]
pub struct AppState {
    pub wallet: Option<Wallet>,
    pub wallet_id: Option<String>,
}

pub async fn run(mut cli: Cli) -> Result<()> {
    let mut state = AppState::default();

    if std::env::var("WALLET_HOME").is_ok() {
        cli.wallet_dir_path = std::env::var("WALLET_HOME").unwrap();
    }

    println!("Tiny Bitcoin Wallet CLI");
    println!("Current: dir='{}', network={}", cli.wallet_dir_path, cli.network);

    loop {
        print!("wallet> ");
        io::stdout().flush().ok();

        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }

        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if line == "help" {
            print_help();
            continue;
        }

        let argv = std::iter::once("wallet".to_string())
            .chain(split_args(line))
            .collect::<Vec<_>>();

        match ReplCmd::try_parse_from(argv) {
            Ok(rc) => {
                if matches!(rc.cmd, Commands::Exit) {
                    println!("Exiting the wallet...");
                    break;
                }
                handle_command(&mut cli, &mut state, rc.cmd).await?;
            }
            Err(e) => eprintln!("{e}"),
        }
    }

    Ok(())
}

async fn handle_command(cli: &mut Cli, state: &mut AppState, cmd: Commands) -> Result<()> {
    match cmd {
        Commands::CreateWallet => {
            let w = handlers::create_wallet(cli)?;
            state.wallet_id = Some(w.id.clone());
            state.wallet = Some(w);
            println!("Wallet loaded into memory.");
        }
        Commands::Load { wallet_id } => {
            state.wallet_id = Some(wallet_id.clone());
            let loaded_wallet  = handlers::load_wallet(cli,wallet_id.as_str())?;
            println!("Wallet loaded into memory.");
            state.wallet = Some(loaded_wallet);
        }
        Commands::Info => {
            match (&state.wallet_id, &mut state.wallet) {
                (Some(id), Some(w)) => {
                    let balance = w.balance().unwrap_or(0);
                    println!("Wallet in memory:");
                    println!("id: {}", id);
                    println!("network: {:?}", w.network);
                    println!("next_receive: {}", w.next_receive);
                    println!("balance: {} sats", balance);
                }
                (Some(id), None) => {
                    println!("Wallet id is set: {id}, but wallet object is not loaded.");
                }
                _ => {
                    println!("No wallet loaded.");
                }
            }
        }
        Commands::Address => {
            match (&state.wallet_id, &mut state.wallet) {
                (Some(id), Some(wallet)) => {
                    let address = wallet.derive_address().expect("wallet not found");
                    println!("Wallet address: {address}");
                },

                (Some(id), None) => {
                    println!("Wallet id is set: {id}, but wallet object is not loaded.");
                }
                _ => {
                    println!("No wallet found.");
                }
            }
        }

        Commands::Balance => {
            match (&state.wallet_id, &mut state.wallet) {
                (Some(id), Some(wallet)) => {
                    let balance = wallet.balance().expect("wallet not found");
                    println!("Wallet balance: {balance} sats");
                },

                (Some(id), None) => {
                    println!("Wallet id is set: {id}, but wallet object is not loaded.");
                }
                _ => {
                    println!("No wallet found.");
                }
            }
        }
        Commands::Exit => {}
    }
    Ok(())
}

fn print_help() {
    println!("Commands:");
    println!("  create-wallet");
    println!("  load --wallet-id <id>");
    println!("  info");
    println!("  exit");
}

fn split_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;

    for c in input.chars() {
        match c {
            '"' => in_quotes = !in_quotes,
            ' ' | '\t' if !in_quotes => {
                if !cur.is_empty() {
                    out.push(cur.clone());
                    cur.clear();
                }
            }
            _ => cur.push(c),
        }
    }

    if !cur.is_empty() {
        out.push(cur);
    }

    out
}