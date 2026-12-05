use std::sync::Arc;

use hmac::{Hmac, Mac};
use rand::Rng;
use rand::distributions::Uniform;
use sha2::{Digest, Sha256};

const TOKEN_BYTES: usize = 32;
const RECOVERY_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const RECOVERY_GROUPS: usize = 4;
const RECOVERY_GROUP_LENGTH: usize = 4;

pub fn random_token() -> String {
    let bytes: [u8; TOKEN_BYTES] = rand::thread_rng().r#gen();
    hex::encode(bytes)
}

pub fn random_digits(count: usize) -> String {
    let digits = Uniform::from(0..10u8);
    rand::thread_rng()
        .sample_iter(digits)
        .take(count)
        .map(|digit| char::from(b'0' + digit))
        .collect()
}

pub fn random_recovery_code() -> String {
    let letters = Uniform::from(0..RECOVERY_ALPHABET.len());
    let mut random = rand::thread_rng();
    (0..RECOVERY_GROUPS)
        .map(|_| {
            (0..RECOVERY_GROUP_LENGTH)
                .map(|_| char::from(RECOVERY_ALPHABET[random.sample(letters)]))
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("-")
}

pub fn fingerprint(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}

#[derive(Clone)]
pub struct ServerSecret {
    key: Arc<Vec<u8>>,
}

impl ServerSecret {
    pub fn from_text(text: &str) -> ServerSecret {
        ServerSecret {
            key: Arc::new(text.as_bytes().to_vec()),
        }
    }

    pub fn sign(&self, text: &str) -> String {
        let mut signer = Hmac::<Sha256>::new_from_slice(&self.key).expect("any key length works");
        signer.update(text.as_bytes());
        hex::encode(signer.finalize().into_bytes())
    }

    pub fn signature_matches(&self, text: &str, signature: &str) -> bool {
        let Ok(expected) = hex::decode(signature) else {
            return false;
        };
        let mut signer = Hmac::<Sha256>::new_from_slice(&self.key).expect("any key length works");
        signer.update(text.as_bytes());
        signer.verify_slice(&expected).is_ok()
    }
}
