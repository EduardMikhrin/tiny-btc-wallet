use crate::network::NetArg;
use anyhow::{anyhow, Result};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum ChainBackend {
    Esplora { url: String },
    Electrum { url: String },
    CoreRpc { url: String, user: String, pass: String },
}

#[derive(Debug, Clone)]
pub struct NetworkConfig {
    pub arg: NetArg,
    pub network: bitcoin::Network,
    pub backend: ChainBackend,
}

impl NetworkConfig {
    pub fn load(
        net: NetArg,
        user: Option<&str>,
        password: Option<&str>,
    ) -> Result<Self> {
        let backend = match net {
            NetArg::Bitcoin => ChainBackend::Esplora {
                url: "https://blockstream.info/api".to_string(),
            },
            NetArg::Testnet => ChainBackend::Esplora {
                url: "https://mempool.space/testnet4/api".to_string(),
            },
            NetArg::Signet => ChainBackend::Esplora {
                url: "https://mempool.space/signet/api".to_string(),
            },
            NetArg::Regtest => {
                let user = user.ok_or_else(|| anyhow!("Core RPC user is required for regtest"))?;
                let pass = password.ok_or_else(|| anyhow!("Core RPC password is required for regtest"))?;

                ChainBackend::CoreRpc {
                    url: "http://127.0.0.1:18443".to_string(),
                    user: user.to_string(),
                    pass: pass.to_string(),
                }
            }
        };

        Ok(Self {
            arg: net,
            network: net.to_btc_network(),
            backend,
        })
    }
}