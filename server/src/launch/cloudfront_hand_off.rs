use std::sync::Arc;

use sha2::{Digest, Sha256};

const SHORTEST_HAND_OFF: usize = 32;
const HAND_OFF_TOO_SHORT: &str =
    "COORDINATE_CLOUDFRONT_HAND_OFF must be a random secret of at least 32 characters";

#[derive(Clone)]
pub struct CloudfrontHandOff {
    fingerprint: Arc<[u8; 32]>,
}

fn fingerprint_of(text: &str) -> [u8; 32] {
    Sha256::digest(text.as_bytes()).into()
}

impl CloudfrontHandOff {
    pub fn new(secret: &str) -> Result<CloudfrontHandOff, String> {
        if secret.trim().len() < SHORTEST_HAND_OFF {
            return Err(HAND_OFF_TOO_SHORT.into());
        }
        Ok(CloudfrontHandOff {
            fingerprint: Arc::new(fingerprint_of(secret.trim())),
        })
    }

    pub fn matches(&self, offered: &str) -> bool {
        let offered = fingerprint_of(offered.trim());
        offered
            .iter()
            .zip(self.fingerprint.iter())
            .fold(0u8, |difference, (left, right)| difference | (left ^ right))
            == 0
    }
}
