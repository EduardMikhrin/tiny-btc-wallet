use clap::ValueEnum;
use std::fmt;
pub mod client;
pub mod config;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum NetArg {
    Bitcoin, // Liquid Mainnet
    Testnet,
    Signet,
    Regtest,
}

impl fmt::Display for NetArg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            NetArg::Bitcoin => "bitcoin",
            NetArg::Testnet => "testnet",
            NetArg::Signet  => "signet",
            NetArg::Regtest => "regtest",
        };
        write!(f, "{s}")
    }
}

impl NetArg {
    pub fn to_btc_network(&self) -> bitcoin::Network {
        match self {
            NetArg::Bitcoin => bitcoin::Network::Bitcoin,
            NetArg::Testnet => bitcoin::Network::Testnet,
            NetArg::Signet => bitcoin::Network::Signet,
            NetArg::Regtest => bitcoin::Network::Regtest,
        }
    }


}