use chrono::Duration;

use super::model::{
    Account, AccountOverview, NewAccountRow, PasswordChange, PasswordReset, SignIn, SignUp,
    SignedInSession,
};
use super::rules::{checked_password, tidy_email, tidy_name, tidy_recovery_code};
use super::sessions::{
    end_every_session, end_session, insert_session, mark_seen, session_count, session_with,
};
use super::store::{
    account_with_email, account_with_id, insert_account, replace_password, replace_recovery,
};
use crate::attempts::limits::{
    RESET_BY_EMAIL_AND_NETWORK, SIGN_IN_BY_EMAIL_AND_NETWORK, SIGN_UP_BY_NETWORK,
};
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
use crate::households::store::households_for_account;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::rows::stored_time;
use crate::platform::secrets::{fingerprint, random_recovery_code, random_token};

const SESSION_LASTS: Duration = Duration::days(30);
const SESSION_SEEN_EVERY: Duration = Duration::hours(1);
const WRONG_DETAILS: &str = "That email and password don't match. Check both and try again.";
const WRONG_RECOVERY: &str = "That email and recovery code don't match.";
const TOO_MANY_TRIES: &str = "Too many tries. Wait a little, then try again.";
const TOO_MANY_SIGN_UPS: &str = "Too many new accounts from this network. Try again in an hour.";
const EMAIL_TAKEN: &str = "That email can't be used. Sign in instead, or use another.";

impl Coordinate {
    pub async fn sign_up(
        &self,
        sign_up: SignUp,
        network: &str,
    ) -> HouseholdResult<SignedInSession> {
        let name = tidy_name(&sign_up.name, "Tell us your name")?;
        let email = tidy_email(&sign_up.email)?;
        let password = checked_password(&sign_up.password)?;
        let by_network = [Subject {
            limit: SIGN_UP_BY_NETWORK,
            who: network,
        }];
        self.ensure_not_paused(&*self.database.lock().await, &by_network, TOO_MANY_SIGN_UPS)
            .await?;
        let recovery_code = random_recovery_code();
        let password_hash = self.passwords.scramble(password).await?;
        let recovery_hash = self.passwords.scramble(&recovery_code).await?;
        let connection = self.database.lock().await;
        self.note_attempts(&connection, &by_network).await?;
        if account_with_email(&connection, &email).await?.is_some() {
            return Err(HouseholdError::Conflict(EMAIL_TAKEN.into()));
        }
        let id = new_id();
        let row = NewAccountRow {
            id: &id,
            email: &email,
            name: &name,
            password_hash: &password_hash,
            recovery_hash: &recovery_hash,
            created_at: &stored_time(self.clock.now()),
        };
        insert_account(&connection, row).await?;
        let token = self.start_session(&connection, &id).await?;
        Ok(SignedInSession {
            token,
            recovery_code: Some(recovery_code),
        })
    }

    pub async fn sign_in(
        &self,
        sign_in: SignIn,
        network: &str,
    ) -> HouseholdResult<SignedInSession> {
        let email = sign_in.email.trim().to_lowercase();
        let who = format!("{email}|{network}");
        let subject = Subject {
            limit: SIGN_IN_BY_EMAIL_AND_NETWORK,
            who: &who,
        };
        self.ensure_not_paused(
            &*self.database.lock().await,
            std::slice::from_ref(&subject),
            TOO_MANY_TRIES,
        )
        .await?;
        let stored = account_with_email(&*self.database.lock().await, &email).await?;
        let password_hash = stored.as_ref().map(|stored| stored.password_hash.as_str());
        let matches = self
            .passwords
            .matches(&sign_in.password, password_hash)
            .await?;
        let connection = self.database.lock().await;
        match stored.filter(|_| matches) {
            Some(stored) => {
                self.forget_attempts(&connection, &subject).await?;
                let token = self.start_session(&connection, &stored.account.id).await?;
                Ok(SignedInSession {
                    token,
                    recovery_code: None,
                })
            }
            None => {
                self.note_attempts(&connection, std::slice::from_ref(&subject))
                    .await?;
                Err(HouseholdError::NotSignedIn(WRONG_DETAILS.into()))
            }
        }
    }

    pub async fn reset_password(
        &self,
        reset: PasswordReset,
        network: &str,
    ) -> HouseholdResult<SignedInSession> {
        let email = reset.email.trim().to_lowercase();
        let new_password = checked_password(&reset.new_password)?;
        let who = format!("{email}|{network}");
        let subject = Subject {
            limit: RESET_BY_EMAIL_AND_NETWORK,
            who: &who,
        };
        self.ensure_not_paused(
            &*self.database.lock().await,
            std::slice::from_ref(&subject),
            TOO_MANY_TRIES,
        )
        .await?;
        let stored = account_with_email(&*self.database.lock().await, &email).await?;
        let recovery_hash = stored.as_ref().map(|stored| stored.recovery_hash.as_str());
        let matches = self
            .passwords
            .matches(&tidy_recovery_code(&reset.recovery_code), recovery_hash)
            .await?;
        let Some(stored) = stored.filter(|_| matches) else {
            self.note_attempts(&*self.database.lock().await, std::slice::from_ref(&subject))
                .await?;
            return Err(HouseholdError::NotSignedIn(WRONG_RECOVERY.into()));
        };
        let recovery_code = random_recovery_code();
        let password_hash = self.passwords.scramble(new_password).await?;
        let recovery_hash = self.passwords.scramble(&recovery_code).await?;
        let connection = self.database.lock().await;
        replace_password(&connection, &stored.account.id, &password_hash).await?;
        replace_recovery(&connection, &stored.account.id, &recovery_hash).await?;
        end_every_session(&connection, &stored.account.id).await?;
        self.forget_attempts(&connection, &subject).await?;
        let token = self.start_session(&connection, &stored.account.id).await?;
        Ok(SignedInSession {
            token,
            recovery_code: Some(recovery_code),
        })
    }

    pub async fn account_for_session(&self, token: &str) -> HouseholdResult<Account> {
        let token_hash = fingerprint(token);
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let session = session_with(&connection, &token_hash)
            .await?
            .filter(|session| session.last_seen_at + SESSION_LASTS > now)
            .ok_or(HouseholdError::Unauthorised)?;
        if session.last_seen_at + SESSION_SEEN_EVERY < now {
            mark_seen(&connection, &token_hash, now).await?;
        }
        account_with_id(&connection, &session.account_id)
            .await?
            .map(|stored| stored.account)
            .ok_or(HouseholdError::Unauthorised)
    }

    pub async fn sign_out(&self, token: &str) -> HouseholdResult<()> {
        end_session(&*self.database.lock().await, &fingerprint(token)).await
    }

    pub async fn sign_out_everywhere(&self, account: &Account) -> HouseholdResult<()> {
        end_every_session(&*self.database.lock().await, &account.id).await
    }

    pub async fn change_password(
        &self,
        account: &Account,
        change: PasswordChange,
    ) -> HouseholdResult<()> {
        let new_password = checked_password(&change.new_password)?;
        self.confirm_password(account, &change.current_password)
            .await?;
        let password_hash = self.passwords.scramble(new_password).await?;
        replace_password(&*self.database.lock().await, &account.id, &password_hash).await
    }

    pub async fn overview(&self, account: &Account) -> HouseholdResult<AccountOverview> {
        let connection = self.database.lock().await;
        Ok(AccountOverview {
            name: account.name.clone(),
            email: account.email.clone(),
            households: households_for_account(&connection, &account.id).await?,
            signed_in_devices: session_count(&connection, &account.id).await?,
        })
    }

    pub(crate) async fn confirm_password(
        &self,
        account: &Account,
        password: &str,
    ) -> HouseholdResult<()> {
        let stored = account_with_id(&*self.database.lock().await, &account.id).await?;
        let password_hash = stored.as_ref().map(|stored| stored.password_hash.as_str());
        if self.passwords.matches(password, password_hash).await? {
            Ok(())
        } else {
            Err(HouseholdError::NotSignedIn(
                "That password isn't right.".into(),
            ))
        }
    }

    async fn start_session(
        &self,
        connection: &libsql::Connection,
        account_id: &str,
    ) -> HouseholdResult<String> {
        let token = random_token();
        insert_session(
            connection,
            &fingerprint(&token),
            account_id,
            self.clock.now(),
        )
        .await?;
        Ok(token)
    }
}
