use base64ct::{Base64UrlUnpadded, Encoding};
use web_push_native::jwt_simple::algorithms::{ECDSAP256KeyPairLike, ES256KeyPair};

use crate::platform::secrets::ServerSecret;

const KEY_PURPOSE: &str = "web push signing key";
const ATTEMPTS: u32 = 8;

pub struct PushKeys {
    pub key_pair: ES256KeyPair,
    pub public_key: String,
}

impl PushKeys {
    pub fn from_secret(secret: &ServerSecret) -> PushKeys {
        let key_pair = (0..ATTEMPTS)
            .find_map(|attempt| {
                let seed = hex::decode(secret.sign(&format!("{KEY_PURPOSE} {attempt}"))).ok()?;
                ES256KeyPair::from_bytes(&seed).ok()
            })
            .expect("an HMAC output is a valid P-256 key within a few tries");
        let public_key = Base64UrlUnpadded::encode_string(
            &key_pair.key_pair().public_key().to_bytes_uncompressed(),
        );
        PushKeys {
            key_pair,
            public_key,
        }
    }
}
