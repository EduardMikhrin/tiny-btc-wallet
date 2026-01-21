mod utils;
mod crypto;


use std::env;
use std::path::PathBuf;
use std::fs::File;

use bitcoin::key::Secp256k1;
use bitcoin::{CompressedPublicKey, Network, OutPoint, TxOut};
use bitcoin::bip32::{Xpriv, Xpub,DerivationPath};
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use std::fs::OpenOptions;
use std::str::FromStr;
use anyhow::{anyhow, Result};
use electrum_client::ClientType;
use crate::network;
use crate::network::client::{new_chain_client, ChainClient};
use crate::network::config::NetworkConfig;
use crate::wallet::utils::generate_new_mnemonic;
use crate::wallet::crypto::encrypt_seed;

#[derive(Serialize, Deserialize)]
pub struct Wallet {
    pub id: String,
    pub network: Network,
    pub xpub: Xpub,
    pub prv: crypto::EncryptedSeed,
    pub next_receive: u32,
    pub next_change: u32,
    pub utxos: Vec<(OutPoint, TxOut)>,

    #[serde(skip)]
    pub client: Option<Box<dyn ChainClient>>,
}

impl std::fmt::Debug for Wallet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wallet")
            .field("id", &self.id)
            .field("network", &self.network)
            .field("xpub", &self.xpub)
            .field("prv", &"********") // Security: Don't log the seed
            .field("next_receive", &self.next_receive)
            .field("next_change", &self.next_change)
            .field("utxos", &self.utxos.len()) // Log count, not full list
            .field("client_connected", &self.client.is_some())
            .finish()
    }
}
impl Wallet {
    pub fn new(network: network::NetArg, mnemonic: Option<String>, password: &str, client: Box< dyn ChainClient> ) -> Wallet {
        let mnemonic_str = mnemonic.unwrap_or_else(|| generate_new_mnemonic().to_string());

        let parsed_mnemonic =
            bip39::Mnemonic::parse_normalized(&mnemonic_str)
                .expect("bip39 mnemonic failed to parse");

        let seed = parsed_mnemonic.to_seed("");

        let master_xprv =
            Xpriv::new_master(network.to_btc_network(), &seed)
                .expect("bip32 master key failed");

        let secp = Secp256k1::new();
        let master_xpub = Xpub::from_priv(&secp, &master_xprv);

        let enc_seed = encrypt_seed(&seed, password);

        Wallet {
            id: Uuid::new_v4().to_string(),
            network: network.to_btc_network(),
            xpub: master_xpub,
            prv: enc_seed,
            next_receive: 0,
            next_change: 0,
            utxos: vec![],
            client: Option::from(client),
        }
    }

    pub fn save(&self) -> Result<()> {
        let dir = Self::wallet_home();
        std::fs::create_dir_all(&dir)?;

        let path = dir.join(format!("wallet_{}.json", self.id));

        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)?;

        serde_json::to_writer_pretty(file, self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        println!("Wallet saved to: {}", path.display());
        Ok(())
    }

    pub fn derive_address(&mut self) -> Result<String> {
        let address = self.receiver_by_index(self.next_receive)?;
        self.next_receive += 1;
        self.save()?;

        Ok(address)
    }

    pub fn change_address(&mut self) -> Result<(String)> {
        let address = self.change_by_index(self.next_change)?;
        self.next_change += 1;
        self.save()?;

        Ok(address)
    }

    pub fn balance(&mut self) -> Result<u64> {
        self.sync()?;
        let total: u64 = self.utxos.iter().map(|(_, txout)| txout.value.to_sat()).sum();
        Ok(total)
    }

    pub fn sync(&mut self) -> Result<()> {
        if let Some(client) = &self.client {
            let utxos = client.sync_utxos(self)?;
            self.utxos = utxos;
            self.save()?;
            Ok(())
        } else {
            Err(anyhow!("No chain client available for syncing"))
        }
    }
    pub fn receiver_by_index(&self, index: u32) -> Result<String> {
        let secp = Secp256k1::new();
        let path = DerivationPath::from_str(&format!("0/{}", index))?;

        let child_xpub = self.xpub.derive_pub(&secp, &path)?;

        let address = bitcoin::Address::p2wpkh(
            &CompressedPublicKey(child_xpub.public_key),
        self.network, );

        Ok(address.to_string())
    }

    pub fn change_by_index(&self, index: u32) -> Result<String> {
        let secp = Secp256k1::new();
        let path = DerivationPath::from_str(&format!("1/{}", index))?;
        let child_xpub = self.xpub.derive_pub(&secp, &path)?;

        let address = bitcoin::Address::p2wpkh(
            &CompressedPublicKey(child_xpub.public_key),
            self.network,
        );

        Ok(address.to_string())
    }

        pub fn load(id: &str, password: &str, client: Box<dyn ChainClient>, network: Network) -> Result<Wallet> {
            let dir = Self::wallet_home();
            let path = dir.join(format!("wallet_{}.json", id));

            let file = File::open(&path)
                .map_err(|e| anyhow!("Can't open wallet file {}: {}", path.display(), e))?;

            let mut loaded_wallet: Wallet = serde_json::from_reader(file)
                .map_err(|e| anyhow!("Can't parse wallet file {}: {}", path.display(), e))?;

            let seed = crypto::decrypt_seed(&loaded_wallet.prv, password)
                .map_err(|e| anyhow!("Decryption failed: {}", e))?;

            let xpriv = Xpriv::new_master(loaded_wallet.network, &seed)
                .map_err(|e| anyhow!("Invalid seed / xpriv: {}", e))?;

            let secp = Secp256k1::new();
            let derived_xpub = Xpub::from_priv(&secp, &xpriv);

            if derived_xpub != loaded_wallet.xpub {
                return Err(anyhow!("Incorrect password for wallet"));
            }

            loaded_wallet.client = Some(client);
            loaded_wallet.network=network;


            loaded_wallet.sync()?;


            Ok(loaded_wallet)
        }

     fn wallet_home() -> PathBuf {
        if let Ok(dir) = env::var("WALLET_HOME") {
            PathBuf::from(dir)
        } else {
            let home = env::var("HOME").expect("HOME not set");
            PathBuf::from(home).join(".tiny-btc-wallet")
        }
    }


}