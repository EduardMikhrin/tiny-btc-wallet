mod utils;
mod crypto;


use std::env;
use std::path::PathBuf;

use bitcoin::key::Secp256k1;
use bitcoin::{Network, OutPoint, TxOut};
use bitcoin::bip32::{Xpriv, Xpub};
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use std::fs::OpenOptions;

use crate::wallet::utils::generate_new_mnemonic;
use crate::wallet::crypto::encrypt_seed;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Wallet {
    pub id: String,
    pub network: Network,
    pub xpub: Xpub,
    pub prv: crypto::EncryptedSeed,
    pub next_receive: u32,
    pub next_change: u32,
    pub utxos: Vec<(OutPoint, TxOut)>,
}

impl Wallet {
    pub fn new(network: Network, mnemonic: Option<String>, password: &str) -> Wallet {
        let mnemonic_str = mnemonic.unwrap_or_else(|| generate_new_mnemonic().to_string());

        let parsed_mnemonic =
            bip39::Mnemonic::parse_normalized(&mnemonic_str)
                .expect("bip39 mnemonic failed to parse");

        let seed = parsed_mnemonic.to_seed("");

        let master_xprv =
            Xpriv::new_master(network, &seed)
                .expect("bip32 master key failed");

        let secp = Secp256k1::new();
        let master_xpub = Xpub::from_priv(&secp, &master_xprv);

        let enc_seed = encrypt_seed(&seed, password);

        Wallet {
            id: Uuid::new_v4().to_string(),
            network,
            xpub: master_xpub,
            prv: enc_seed,
            next_receive: 0,
            next_change: 0,
            utxos: vec![],
        }
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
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

        println!("Wallet saved: {}", path.display());
        Ok(())
    }

    pub fn load(&self, passkey: String) -> Result<Wallet, std::io::Error> {
        let dir = Self::wallet_home();
        let path = dir.join(format!("wallet_{}.json", self.id));

        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)?;

        Ok(serde_json::from_reader(file)?)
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