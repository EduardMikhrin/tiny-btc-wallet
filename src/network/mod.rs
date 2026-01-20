use clap::ValueEnum;
use std::fmt;
mod client;
mod config;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum NetArg {
    Bitcoin, // Liquid Mainnet
    Testnet,
    Signet,
    Regtest,
}

pub struct NetworkConfig {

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
    pub fn to_btc_network(&self) -> anyhow::Result<bitcoin::Network>{
        match self {
            NetArg::Bitcoin => Ok(bitcoin::Network::Bitcoin),
            NetArg::Testnet => Ok(bitcoin::Network::Testnet),
            NetArg::Signet => Ok(bitcoin::Network::Signet),
            NetArg::Regtest => Ok(bitcoin::Network::Regtest),
        }
    }


}