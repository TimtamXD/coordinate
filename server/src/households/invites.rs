use chrono::Duration;

use super::invite_store::{
    NewInvite, forget_invite, household_with_invite, live_invite, replace_invite,
};
use super::invite_tokens::token_from_signature;
use super::model::{InviteLink, InvitePreview, InvitedTo};
use crate::attempts::limits::{EVERYONE, WRONG_CODES_BY_NETWORK, WRONG_CODES_EVERYWHERE};
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
use crate::members::store::people_count;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::rows::stored_time;
use crate::platform::secrets::random_token;

const INVITE_LASTS: Duration = Duration::days(7);
pub const LINK_NOT_WORKING: &str = "This invite link isn't working. Invite links last 7 days and can be stopped sooner. Ask for a new one.";
const TOO_MANY_LINKS: &str = "Too many wrong invite links. Opening them is paused for an hour.";

impl Coordinate {
    pub async fn invite_link(
        &self,
        household_id: &str,
        made_by_member_id: &str,
    ) -> HouseholdResult<InviteLink> {
        let connection = self.database.lock().await;
        let now = self.clock.now();
        if let Some(live) = live_invite(&connection, household_id, &stored_time(now)).await? {
            return Ok(InviteLink {
                token: self.invite_token(household_id, &live.nonce),
                expires_at: live.expires_at,
            });
        }
        let nonce = random_token();
        let token = self.invite_token(household_id, &nonce);
        let expires_at = stored_time(now + INVITE_LASTS);
        replace_invite(
            &connection,
            NewInvite {
                household_id,
                nonce: &nonce,
                token_hash: &self.invite_hash(&token),
                made_by_member_id,
                expires_at: &expires_at,
            },
        )
        .await?;
        Ok(InviteLink { token, expires_at })
    }

    pub async fn stop_invite_link(&self, household_id: &str) -> HouseholdResult<()> {
        forget_invite(&*self.database.lock().await, household_id).await
    }

    pub async fn invite_preview(
        &self,
        token: &str,
        network: &str,
    ) -> HouseholdResult<InvitePreview> {
        let guesses = [
            Subject {
                limit: WRONG_CODES_BY_NETWORK,
                who: network,
            },
            Subject {
                limit: WRONG_CODES_EVERYWHERE,
                who: EVERYONE,
            },
        ];
        let connection = self.database.lock().await;
        self.ensure_not_paused(&connection, &guesses, TOO_MANY_LINKS)
            .await?;
        let now = stored_time(self.clock.now());
        let Some(InvitedTo {
            household,
            invited_by,
        }) = household_with_invite(&connection, &self.invite_hash(token), &now).await?
        else {
            self.note_attempts(&connection, &guesses).await?;
            return Err(HouseholdError::NoMatch(LINK_NOT_WORKING.into()));
        };
        Ok(InvitePreview {
            people: people_count(&connection, &household.id).await?,
            household_name: household.name,
            invited_by,
        })
    }

    pub(crate) fn invite_hash(&self, token: &str) -> String {
        self.secret.sign(&format!("invite-token|{token}"))
    }

    fn invite_token(&self, household_id: &str, nonce: &str) -> String {
        token_from_signature(
            &self
                .secret
                .sign(&format!("invite-link|{household_id}|{nonce}")),
        )
    }
}
