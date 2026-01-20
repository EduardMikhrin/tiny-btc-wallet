use crate::network::NetArg;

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
    pub wallet_home: PathBuf,
}

impl NetworkConfig {
    pub fn from_cli(net: NetArg, base_wallet_dir: &str) -> Self {
        let base = PathBuf::from(base_wallet_dir);
        let wallet_home = base.join(net.dir_name());

        let backend = match net {
            NetArg::Bitcoin => ChainBackend::Esplora {
                url: "https://blockstream.info/api".to_string(),
            },
            NetArg::Testnet => ChainBackend::Esplora {
                url: "https://blockstream.info/testnet/api".to_string(),
            },
            NetArg::Signet => ChainBackend::Esplora {
                url: "https://mempool.space/signet/api".to_string(),
            },
            NetArg::Regtest => ChainBackend::CoreRpc {
                url: "http://127.0.0.1:18443".to_string(),
                user: "user".to_string(),
                pass: "pass".to_string(),
            },
        };

        Self {
            arg: net,
            network: net.to_btc_network(),
            backend,
            wallet_home,
        }
    }
}