use bip39::Mnemonic;
use rand::RngCore;

pub fn generate_new_mnemonic() -> Mnemonic {
    let mut entropy = [0u8; 32];
    rand::rng().fill_bytes(&mut entropy[..]);

    let mnemonic = Mnemonic::from_entropy(&entropy).expect("Mnemonic generation failure");

    mnemonic
}