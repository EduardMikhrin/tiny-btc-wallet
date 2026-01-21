use std::str::FromStr;
use anyhow::Result;
use bitcoin::{Txid, Transaction, OutPoint, TxOut, Address, Amount};
use crate::network;
use esplora_client::{BlockingClient, Builder};
use crate::wallet::Wallet;
use electrum_client::{Client, ElectrumApi};
use bitcoincore_rpc::{Auth, RpcApi};

pub trait ChainClient {
    fn broadcast(&self, tx: &Transaction) -> Result<Txid>;
    fn sync_utxos(&self, wallet: &Wallet) -> Result<Vec<(OutPoint, TxOut)>>;
}

pub fn new_chain_client(cfg: &network::config::NetworkConfig) -> Result<Box<dyn ChainClient>> {
    match &cfg.backend {
        network::config::ChainBackend::Esplora { url } => {
            Ok(Box::new(EsploraChainClient::new(url)?))
        }
        network::config::ChainBackend::Electrum { url } => {
            Ok(Box::new(ElectrumChainClient::new(url)?))
        }
        network::config::ChainBackend::CoreRpc { url, user, pass } => {
            Ok(Box::new(CoreRpcChainClient::new(url, user.clone(), pass.clone())?))
        }
    }
}

pub struct EsploraChainClient {
    client: BlockingClient,
}

impl EsploraChainClient {
    pub fn new(url: &str) -> Result<Self> {
        Ok(EsploraChainClient {
            client: Builder::new(url).build_blocking(),
        })
    }
}

impl ChainClient for EsploraChainClient {
    fn sync_utxos(&self, wallet: &Wallet) -> Result<Vec<(OutPoint, TxOut)>> {
        let mut utxos: Vec<(OutPoint, TxOut)> = Vec::new();
        let mut i = 0;

        while i <= wallet.next_receive {
            let addr_str = wallet.receiver_by_index(i)?;
            let mut addr = Address::from_str(&addr_str)?.assume_checked();
            let mut found_utxos = self.client.get_address_utxos(&addr)?;
            for u in found_utxos {
                utxos.push((
                    OutPoint::new(u.txid, u.vout),
                    TxOut {
                        value: u.value,
                        script_pubkey: addr.script_pubkey(),
                    }
                ));
            }

            addr = Address::from_str(&wallet.change_by_index(i)?)?.assume_checked();
            found_utxos = self.client.get_address_utxos(&addr)?;

            for u in found_utxos {
                utxos.push((
                    OutPoint::new(u.txid, u.vout),
                    TxOut {
                        value: u.value,
                        script_pubkey: addr.script_pubkey(),
                    }
                ));
            }

            i += 1;
        }

        Ok(utxos)
    }

    fn broadcast(&self, tx: &Transaction) -> Result<Txid> {
        self.client.broadcast(tx)?;
        Ok(tx.txid())
    }
}

pub struct ElectrumChainClient {
    client: Client,
}

impl ElectrumChainClient {
    pub fn new(url: &str) -> Result<Self> {
        Ok(ElectrumChainClient {
            client: Client::new(url)?,
        })
    }
}

impl ChainClient for ElectrumChainClient {
    fn sync_utxos(&self, wallet: &Wallet) -> Result<Vec<(OutPoint, TxOut)>> {
        let mut utxos: Vec<(OutPoint, TxOut)> = Vec::new();
        let mut i = 0;

        while i <= wallet.next_receive {
            let addr_str = wallet.receiver_by_index(i)?;
            let mut addr = Address::from_str(&addr_str)?.assume_checked();

            let mut found_utxos = self.client.script_list_unspent(&addr.script_pubkey())?;
            for item in found_utxos {
                utxos.push((
                    OutPoint::new(item.tx_hash, item.tx_pos as u32),
                    TxOut {
                        value: Amount::from_sat(item.value),
                        script_pubkey: addr.script_pubkey(),
                    },
                ));
            }

            addr = Address::from_str(&wallet.change_by_index(i)?)?.assume_checked();
            found_utxos = self.client.script_list_unspent(&addr.script_pubkey())?;
            for item in found_utxos {
                utxos.push((
                    OutPoint::new(item.tx_hash, item.tx_pos as u32),
                    TxOut {
                        value: Amount::from_sat(item.value),
                        script_pubkey: addr.script_pubkey(),
                    },
                ));
            }

            i += 1;
        }

        Ok(utxos)
    }

    fn broadcast(&self, tx: &Transaction) -> Result<Txid> {
        self.client.transaction_broadcast(tx)?;
        Ok(tx.txid())
    }
}

pub struct CoreRpcChainClient {
    client: bitcoincore_rpc::Client,
}

impl CoreRpcChainClient {
    pub fn new(url: &str, user: String, pass: String) -> Result<Self> {
        Ok(CoreRpcChainClient {
            client: bitcoincore_rpc::Client::new(
                url,
                Auth::UserPass(user, pass),
            )?,
        })
    }
}

impl ChainClient for CoreRpcChainClient {
    fn sync_utxos(&self, wallet: &Wallet) -> Result<Vec<(OutPoint, TxOut)>> {
        let mut descriptors = Vec::new();
        let mut i = 0;

        while i <= wallet.next_receive {
            let recv_addr = wallet.receiver_by_index(i)?;
            descriptors.push(bitcoincore_rpc::json::ScanTxOutRequest::Single(format!("addr({})", recv_addr)));

            let change_addr = wallet.change_by_index(i)?;
            descriptors.push(bitcoincore_rpc::json::ScanTxOutRequest::Single(format!("addr({})", change_addr)));

            i += 1;
        }

        let scan_result = self.client.scan_tx_out_set_blocking(&descriptors)?;

        let mut utxos = Vec::new();

        for unspent in scan_result.unspents {
            utxos.push((
                OutPoint::new(unspent.txid, unspent.vout),
                TxOut {
                    value: unspent.amount,
                    script_pubkey: unspent.script_pub_key,
                }
            ));
        }

        Ok(utxos)
    }

    fn broadcast(&self, tx: &Transaction) -> Result<Txid> {
        let txid = self.client.send_raw_transaction(tx)?;
        Ok(txid)
    }
}