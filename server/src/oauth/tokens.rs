use chrono::Duration;

use super::connection_store::{
    FreshTokens, NewConnection, connection_that_used, connection_with_refresh,
    forget_stolen_connection, replace_tokens, save_connection,
};
use super::model::{ACCESS_LASTS_SECONDS, OAuthProblem, REFRESH_LASTS_DAYS, TokenRequest, Tokens};
use super::rules::verifier_matches;
use super::service::{OAuthResult, problem};
use super::store::take_sign_in_code;
use crate::coordinate::Coordinate;
use crate::platform::ids::new_id;
use crate::platform::secrets::{fingerprint, random_token};

impl Coordinate {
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
        Tokens {
            access_token: access,
            token_type: "Bearer",
            expires_in: ACCESS_LASTS_SECONDS,
            refresh_token: refresh,
        }
    }

    async fn tokens_for_code(&self, request: TokenRequest) -> OAuthResult<Tokens> {
        let (Some(code), Some(verifier), Some(app_id)) =
            (request.code, request.code_verifier, request.client_id)
        else {
            return problem(OAuthProblem::InvalidRequest);
        };
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let Some(sign_in) = take_sign_in_code(&connection, &fingerprint(&code), now).await? else {
            return problem(OAuthProblem::InvalidGrant);
        };
        let same_return = request.redirect_uri.as_deref() == Some(sign_in.return_address.as_str());
        let is_good = sign_in.client_id == app_id
            && sign_in.expires_at > now
            && same_return
            && verifier_matches(&sign_in.challenge, &verifier);
        if !is_good {
            return problem(OAuthProblem::InvalidGrant);
        }
        let (access, refresh) = self.fresh_tokens();
        save_connection(
            &connection,
            NewConnection {
                id: &new_id(),
                app_id: &app_id,
                member_id: &sign_in.member_id,
                access_hash: &fingerprint(&access),
                access_expires_at: now + Duration::seconds(ACCESS_LASTS_SECONDS),
                refresh_hash: &fingerprint(&refresh),
                refresh_expires_at: now + Duration::days(REFRESH_LASTS_DAYS),
                now,
            },
        )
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
        let Some(app_connection) = connection_with_refresh(&connection, &refresh_hash, now).await?
        else {
            if let Some(stolen) = connection_that_used(&connection, &refresh_hash).await? {
                forget_stolen_connection(&connection, &stolen).await?;
            }
            return problem(OAuthProblem::InvalidGrant);
        };
        if request
            .client_id
            .is_some_and(|app_id| app_id != app_connection.client_id)
        {
            return problem(OAuthProblem::InvalidGrant);
        }
        let (access, new_refresh) = self.fresh_tokens();
        replace_tokens(
            &connection,
            &app_connection.id,
            &refresh_hash,
            FreshTokens {
                access_hash: &fingerprint(&access),
                access_expires_at: now + Duration::seconds(ACCESS_LASTS_SECONDS),
                refresh_hash: &fingerprint(&new_refresh),
                refresh_expires_at: now + Duration::days(REFRESH_LASTS_DAYS),
            },
        )
        .await?;
        Ok(Self::tokens(access, new_refresh))
    }
}
