use chrono::Duration;
use libsql::Connection;

use super::model::{
    ACCESS_LASTS_SECONDS, AppRegistration, Approval, Approved, ConnectedApp, ConsentDetails,
    OAuthProblem, REFRESH_LASTS_DAYS, RegisteredApp, SIGN_IN_CODE_LASTS_SECONDS, SignInCode,
    StoredApp, TokenRequest, Tokens, UNNAMED_APP,
};
use super::rules::{is_allowed_return_address, matches_registered, returns_to, tidy_app_name, verifier_matches};
use super::store::{
    FreshTokens, NewConnection, app_with_id, connected_apps_of, connection_that_used,
    connection_with_access, connection_with_refresh, forget_connection,
    forget_connections_of_account, forget_stolen_connection, note_connection_used, replace_tokens,
    save_app, save_connection, save_sign_in_code, take_sign_in_code,
};
use crate::accounts::model::Account;
use crate::attempts::limits::APP_REGISTRATIONS_BY_NETWORK;
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::members::model::{Access, Actor};
use crate::members::store::member_with_id;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::secrets::{fingerprint, random_token};

const PKCE_METHOD: &str = "S256";
const MOST_RETURN_ADDRESSES: usize = 5;

pub type OAuthResult<T> = Result<T, OAuthOutcome>;

pub enum OAuthOutcome {
    Problem(OAuthProblem),
    Failed(HouseholdError),
}

impl From<HouseholdError> for OAuthOutcome {
    fn from(error: HouseholdError) -> OAuthOutcome {
        match error {
            HouseholdError::Paused { .. } | HouseholdError::TooMany(_) => OAuthOutcome::Problem(OAuthProblem::SlowDown),
            other => OAuthOutcome::Failed(other),
        }
    }
}

fn problem<T>(problem: OAuthProblem) -> OAuthResult<T> {
    Err(OAuthOutcome::Problem(problem))
}

fn with_query(address: &str, pairs: &[(&str, &str)]) -> String {
    let joiner = if address.contains('?') { '&' } else { '?' };
    let query: Vec<String> = pairs
        .iter()
        .map(|(name, value)| format!("{name}={}", encode_query_value(value)))
        .collect();
    format!("{address}{joiner}{}", query.join("&"))
}

fn encode_query_value(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

impl Coordinate {
    pub async fn register_app(&self, network: &str, registration: AppRegistration) -> OAuthResult<RegisteredApp> {
        let connection = self.database.lock().await;
        let subject = Subject { limit: APP_REGISTRATIONS_BY_NETWORK, who: network };
        self.claim_attempt(&connection, &subject, "Too many apps registered. Try again later.").await?;
        let addresses = registration.redirect_uris;
        let all_allowed = addresses.iter().all(|address| is_allowed_return_address(address));
        if addresses.is_empty() || addresses.len() > MOST_RETURN_ADDRESSES || !all_allowed {
            return problem(OAuthProblem::InvalidRedirect);
        }
        let app = StoredApp {
            id: new_id(),
            name: tidy_app_name(registration.client_name.as_deref(), UNNAMED_APP),
            return_addresses: addresses,
        };
        save_app(&connection, &app, self.clock.now()).await?;
        Ok(RegisteredApp {
            client_id: app.id,
            client_name: app.name,
            redirect_uris: app.return_addresses,
            token_endpoint_auth_method: "none",
            grant_types: ["authorization_code", "refresh_token"],
            response_types: ["code"],
        })
    }

    async fn app_returning_to(&self, connection: &Connection, app_id: &str, address: &str) -> HouseholdResult<StoredApp> {
        let app = app_with_id(connection, app_id)
            .await?
            .ok_or_else(|| HouseholdError::Invalid("This link isn't valid. Start again from your AI app.".into()))?;
        if !app.return_addresses.iter().any(|registered| matches_registered(registered, address)) {
            return Err(HouseholdError::Invalid("This link isn't valid. Start again from your AI app.".into()));
        }
        Ok(app)
    }

    pub async fn consent_details(&self, app_id: &str, address: &str) -> HouseholdResult<ConsentDetails> {
        let connection = self.database.lock().await;
        let app = self.app_returning_to(&connection, app_id, address).await?;
        Ok(ConsentDetails { name: app.name, returns_to: returns_to(address) })
    }

    pub async fn approve_app(&self, account: &Account, approval: Approval) -> HouseholdResult<Approved> {
        if approval.code_challenge_method != PKCE_METHOD || approval.code_challenge.is_empty() {
            return Err(HouseholdError::Invalid("This app must use a secure sign-in (PKCE S256).".into()));
        }
        let access = self.dashboard_access(account, &approval.household_id).await?;
        let connection = self.database.lock().await;
        self.app_returning_to(&connection, &approval.client_id, &approval.redirect_uri).await?;
        let code = random_token();
        let sign_in_code = SignInCode {
            client_id: approval.client_id,
            member_id: access.actor.member.id,
            return_address: approval.redirect_uri,
            challenge: approval.code_challenge,
            expires_at: self.clock.now() + Duration::seconds(SIGN_IN_CODE_LASTS_SECONDS),
        };
        save_sign_in_code(&connection, &fingerprint(&code), &sign_in_code).await?;
        let mut pairs = vec![("code", code.as_str())];
        if let Some(state) = approval.state.as_deref() {
            pairs.push(("state", state));
        }
        Ok(Approved { redirect_to: with_query(&sign_in_code.return_address, &pairs) })
    }

    pub async fn hand_out_tokens(&self, request: TokenRequest) -> OAuthResult<Tokens> {
        match request.grant_type.as_str() {
            "authorization_code" => self.tokens_for_code(request).await,
            "refresh_token" => self.tokens_for_refresh(request).await,
            _ => problem(OAuthProblem::UnsupportedGrant),
        }
    }

    fn fresh_tokens(&self) -> (String, String) {
        (random_token(), random_token())
    }

    fn tokens(access: String, refresh: String) -> Tokens {
        Tokens { access_token: access, token_type: "Bearer", expires_in: ACCESS_LASTS_SECONDS, refresh_token: refresh }
    }

    async fn tokens_for_code(&self, request: TokenRequest) -> OAuthResult<Tokens> {
        let (Some(code), Some(verifier), Some(app_id)) = (request.code, request.code_verifier, request.client_id) else {
            return problem(OAuthProblem::InvalidRequest);
        };
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let Some(sign_in) = take_sign_in_code(&connection, &fingerprint(&code)).await? else {
            return problem(OAuthProblem::InvalidGrant);
        };
        let same_return = request.redirect_uri.as_deref().is_none_or(|address| address == sign_in.return_address);
        let is_good = sign_in.client_id == app_id && sign_in.expires_at > now && same_return && verifier_matches(&sign_in.challenge, &verifier);
        if !is_good {
            return problem(OAuthProblem::InvalidGrant);
        }
        let (access, refresh) = self.fresh_tokens();
        save_connection(&connection, NewConnection {
            id: &new_id(),
            app_id: &app_id,
            member_id: &sign_in.member_id,
            access_hash: &fingerprint(&access),
            access_expires_at: now + Duration::seconds(ACCESS_LASTS_SECONDS),
            refresh_hash: &fingerprint(&refresh),
            refresh_expires_at: now + Duration::days(REFRESH_LASTS_DAYS),
            now,
        })
        .await?;
        Ok(Self::tokens(access, refresh))
    }

    async fn tokens_for_refresh(&self, request: TokenRequest) -> OAuthResult<Tokens> {
        let Some(refresh) = request.refresh_token else {
            return problem(OAuthProblem::InvalidRequest);
        };
        let now = self.clock.now();
        let refresh_hash = fingerprint(&refresh);
        let connection = self.database.lock().await;
        let Some(app_connection) = connection_with_refresh(&connection, &refresh_hash, now).await? else {
            if let Some(stolen) = connection_that_used(&connection, &refresh_hash).await? {
                forget_stolen_connection(&connection, &stolen).await?;
            }
            return problem(OAuthProblem::InvalidGrant);
        };
        if request.client_id.is_some_and(|app_id| app_id != app_connection.client_id) {
            return problem(OAuthProblem::InvalidGrant);
        }
        let (access, new_refresh) = self.fresh_tokens();
        replace_tokens(&connection, &app_connection.id, &refresh_hash, FreshTokens {
            access_hash: &fingerprint(&access),
            access_expires_at: now + Duration::seconds(ACCESS_LASTS_SECONDS),
            refresh_hash: &fingerprint(&new_refresh),
            refresh_expires_at: now + Duration::days(REFRESH_LASTS_DAYS),
        })
        .await?;
        Ok(Self::tokens(access, new_refresh))
    }

    pub(crate) async fn app_access(&self, token: &str) -> HouseholdResult<HouseholdAccess> {
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let app_connection = connection_with_access(&connection, &fingerprint(token), now)
            .await?
            .ok_or(HouseholdError::Unauthorised)?;
        let member = member_with_id(&connection, &app_connection.member_id)
            .await?
            .ok_or(HouseholdError::Unauthorised)?;
        let app_name = app_with_id(&connection, &app_connection.client_id).await?.map(|app| app.name);
        note_connection_used(&connection, &app_connection.id, now).await?;
        Ok(HouseholdAccess {
            household: self.household(&member.household_id),
            actor: Actor { member, agent: app_name, access: Access::Agent },
        })
    }

    pub async fn connected_apps(&self, actor: &Actor) -> HouseholdResult<Vec<ConnectedApp>> {
        connected_apps_of(&*self.database.lock().await, &actor.member.id).await
    }

    pub async fn disconnect_app(&self, actor: &Actor, connection_id: &str) -> HouseholdResult<()> {
        let removed = forget_connection(&*self.database.lock().await, &actor.member.id, connection_id).await?;
        if removed == 0 {
            return Err(HouseholdError::NotFound("That connected app".into()));
        }
        Ok(())
    }

    pub(crate) async fn disconnect_apps_of_account(&self, connection: &Connection, account: &Account) -> HouseholdResult<()> {
        forget_connections_of_account(connection, &account.id).await
    }
}
