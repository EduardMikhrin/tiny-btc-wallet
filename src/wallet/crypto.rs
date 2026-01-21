use aes_gcm::{Aes256Gcm, Key, Nonce};
use aes_gcm::aead::{Aead, KeyInit};
use argon2::{Argon2};
use rand::RngCore;

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedSeed {
    pub kdf: String,
    pub salt_b64: String,
    pub nonce_b64: String,
    pub ct_b64: String,
}

fn derive_key_argon2id(password: &str, salt: &[u8; 16]) -> [u8; 32] {
    let argon2 = Argon2::default();

    let mut key = [0u8; 32];

    argon2
        .hash_password_into(password.as_bytes(), salt.as_slice(), &mut key)
        .expect("argon2 kdf failed");

    key
}

pub fn encrypt_seed(seed_64: &[u8; 64], password: &str) -> EncryptedSeed {
    let mut salt = [0u8; 16];
    rand::rng().fill_bytes(&mut salt);

    let key_bytes = derive_key_argon2id(password, &salt);
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key_bytes));

    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill_bytes(&mut nonce_bytes);

    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), seed_64.as_slice())
        .expect("encrypt failed");

    EncryptedSeed {
        kdf: "argon2id".to_string(),
        salt_b64: base64::encode(salt),
        nonce_b64: base64::encode(nonce_bytes),
        ct_b64: base64::encode(ct),
    }
}

pub fn decrypt_seed(enc: &EncryptedSeed, password: &str) -> Result<[u8; 64], String> {
    if enc.kdf != "argon2id" {
        return Err("unsupported kdf".to_string());
    }

    let salt_vec = base64::decode(&enc.salt_b64).map_err(|_| "bad salt b64")?;
    let nonce_vec = base64::decode(&enc.nonce_b64).map_err(|_| "bad nonce b64")?;
    let ct = base64::decode(&enc.ct_b64).map_err(|_| "bad ct b64")?;

    let salt: [u8; 16] = salt_vec.try_into().map_err(|_| "salt wrong size")?;
    let nonce: [u8; 12] = nonce_vec.try_into().map_err(|_| "nonce wrong size")?;

    let key_bytes = derive_key_argon2id(password, &salt);
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key_bytes));

    let pt = cipher
        .decrypt(Nonce::from_slice(&nonce), ct.as_ref())
        .map_err(|_| "wrong password or corrupted data")?;

    let seed: [u8; 64] = pt.try_into().map_err(|_| "seed wrong size")?;
    Ok(seed)
}