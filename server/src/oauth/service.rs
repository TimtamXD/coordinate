use chrono::Duration;
use libsql::Connection;

use super::model::{
    AppRegistration, Approval, Approved, ConsentDetails, OAuthProblem, RegisteredApp,
    SIGN_IN_CODE_LASTS_SECONDS, SignInCode, StoredApp, UNNAMED_APP,
};
use super::rules::{is_allowed_return_address, matches_registered, returns_to, tidy_app_name};
use super::store::{app_with_id, save_app, save_sign_in_code};
use crate::accounts::model::Account;
use crate::attempts::limits::APP_REGISTRATIONS_BY_NETWORK;
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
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
            HouseholdError::Paused { .. } | HouseholdError::TooMany(_) => {
                OAuthOutcome::Problem(OAuthProblem::SlowDown)
            }
            other => OAuthOutcome::Failed(other),
        }
    }
}

pub(super) fn problem<T>(problem: OAuthProblem) -> OAuthResult<T> {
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
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

impl Coordinate {
    pub async fn register_app(
        &self,
        network: &str,
        registration: AppRegistration,
    ) -> OAuthResult<RegisteredApp> {
        let connection = self.database.lock().await;
        let subject = Subject {
            limit: APP_REGISTRATIONS_BY_NETWORK,
            who: network,
        };
        self.claim_attempt(
            &connection,
            &subject,
            "Too many apps registered. Try again later.",
        )
        .await?;
        let addresses = registration.redirect_uris;
        let all_allowed = addresses
            .iter()
            .all(|address| is_allowed_return_address(address));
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

    async fn app_returning_to(
        &self,
        connection: &Connection,
        app_id: &str,
        address: &str,
    ) -> HouseholdResult<StoredApp> {
        let app = app_with_id(connection, app_id).await?.ok_or_else(|| {
            HouseholdError::Invalid("This link isn't valid. Start again from your AI app.".into())
        })?;
        if !app
            .return_addresses
            .iter()
            .any(|registered| matches_registered(registered, address))
        {
            return Err(HouseholdError::Invalid(
                "This link isn't valid. Start again from your AI app.".into(),
            ));
        }
        Ok(app)
    }

    pub async fn consent_details(
        &self,
        app_id: &str,
        address: &str,
    ) -> HouseholdResult<ConsentDetails> {
        let connection = self.database.lock().await;
        let app = self.app_returning_to(&connection, app_id, address).await?;
        Ok(ConsentDetails {
            name: app.name,
            returns_to: returns_to(address),
        })
    }

    pub async fn approve_app(
        &self,
        account: &Account,
        approval: Approval,
    ) -> HouseholdResult<Approved> {
        if approval.code_challenge_method != PKCE_METHOD || approval.code_challenge.is_empty() {
            return Err(HouseholdError::Invalid(
                "This app must use a secure sign-in (PKCE S256).".into(),
            ));
        }
        let access = self
            .dashboard_access(account, &approval.household_id)
            .await?;
        let connection = self.database.lock().await;
        self.app_returning_to(&connection, &approval.client_id, &approval.redirect_uri)
            .await?;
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
        Ok(Approved {
            redirect_to: with_query(&sign_in_code.return_address, &pairs),
        })
    }
}
