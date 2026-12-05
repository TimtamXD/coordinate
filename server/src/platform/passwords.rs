use std::sync::{Arc, OnceLock};

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use rand::rngs::OsRng;
use tokio::sync::Semaphore;

use super::errors::{HouseholdError, HouseholdResult};

const MEMORY_KIBIBYTES: u32 = 19_456;
const PASSES: u32 = 2;
const LANES: u32 = 1;
const HASHES_AT_ONCE: usize = 4;

#[derive(Clone)]
pub struct PasswordGuard {
    hashing_slots: Arc<Semaphore>,
}

impl Default for PasswordGuard {
    fn default() -> PasswordGuard {
        PasswordGuard {
            hashing_slots: Arc::new(Semaphore::new(HASHES_AT_ONCE)),
        }
    }
}

static STAND_IN_HASH: OnceLock<String> = OnceLock::new();

fn stand_in_hash() -> &'static str {
    STAND_IN_HASH.get_or_init(|| {
        let salt = SaltString::generate(&mut OsRng);
        slow_hasher()
            .hash_password(b"nobody has this password", &salt)
            .map(|hash| hash.to_string())
            .unwrap_or_default()
    })
}

fn slow_hasher() -> Argon2<'static> {
    let params = Params::new(MEMORY_KIBIBYTES, PASSES, LANES, None).expect("fixed parameters");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
}

impl PasswordGuard {
    pub async fn scramble(&self, secret: &str) -> HouseholdResult<String> {
        let secret = secret.to_string();
        self.run_slowly(move || {
            let salt = SaltString::generate(&mut OsRng);
            slow_hasher()
                .hash_password(secret.as_bytes(), &salt)
                .map(|hash| hash.to_string())
                .map_err(|_| HouseholdError::Corrupt("could not scramble a password".into()))
        })
        .await
    }

    pub async fn matches(&self, secret: &str, scrambled: Option<&str>) -> HouseholdResult<bool> {
        let secret = secret.to_string();
        let is_known = scrambled.is_some();
        let scrambled = scrambled.map(str::to_string);
        let matched = self
            .run_slowly(move || {
                let scrambled = scrambled.as_deref().unwrap_or_else(|| stand_in_hash());
                Ok(PasswordHash::new(scrambled)
                    .map(|hash| {
                        slow_hasher()
                            .verify_password(secret.as_bytes(), &hash)
                            .is_ok()
                    })
                    .unwrap_or(false))
            })
            .await?;
        Ok(is_known && matched)
    }

    async fn run_slowly<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> HouseholdResult<T> + Send + 'static,
    ) -> HouseholdResult<T> {
        let _slot = self
            .hashing_slots
            .acquire()
            .await
            .map_err(|_| HouseholdError::Corrupt("password checks stopped".into()))?;
        tokio::task::spawn_blocking(work)
            .await
            .map_err(|_| HouseholdError::Corrupt("password check failed".into()))?
    }
}
