use chrono::Duration;

use super::delivery::{deliver, held_back};
use super::model::{PingDraft, PingSent, PingsView};
use super::ping_store::{
    NewPing, insert_ping, mark_ping_read, ping_with_id, pings_from_since, pings_from_to_since,
    pings_sent_by, unread_pings_for,
};
use super::rules::{
    ONE_PERSON_WINDOW_MINUTES, PINGS_PER_HOUR, PINGS_TO_ONE_PERSON_PER_WINDOW, RECENT_PING_DAYS,
    cleaned_ping,
};
use super::settings_store::settings_of;
use super::wording::{TOO_MANY_PINGS_THIS_HOUR, ping_notice, too_many_pings_to};
use crate::household::Household;
use crate::members::model::{Actor, Member};
use crate::members::store::member_in;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;

impl Household {
    pub async fn ping(&self, actor: &Actor, draft: PingDraft) -> HouseholdResult<PingSent> {
        let message = cleaned_ping(&draft.message)?;
        let recipient = self.someone_else_here(actor, &draft.to).await?;
        self.check_ping_limits(actor, &recipient).await?;
        let ping_id = new_id();
        let settings = {
            let connection = self.database.lock().await;
            insert_ping(
                &connection,
                NewPing {
                    id: &ping_id,
                    household_id: &self.id,
                    from_member_id: &actor.member.id,
                    to_member_id: &recipient.id,
                    message: &message,
                    sent_at: self.clock.now(),
                },
            )
            .await?;
            settings_of(&connection, &recipient.id).await?
        };
        let reached = match held_back(&settings, settings.pings, self.clock.now_utc()) {
            Some(reach) => reach,
            None => {
                let notice = ping_notice(&ping_id, &actor.member.name, &message);
                deliver(&self.database, &self.push, &recipient.id, &notice).await?
            }
        };
        let ping = ping_with_id(&*self.database.lock().await, &ping_id)
            .await?
            .ok_or_else(|| HouseholdError::Corrupt("a ping just saved".into()))?;
        Ok(PingSent { ping, reached })
    }

    pub async fn pings(&self, actor: &Actor) -> HouseholdResult<PingsView> {
        let since = self.clock.now() - Duration::days(RECENT_PING_DAYS);
        let connection = self.database.lock().await;
        Ok(PingsView {
            for_you: unread_pings_for(&connection, &actor.member.id, since).await?,
            sent: pings_sent_by(&connection, &actor.member.id, since).await?,
        })
    }

    pub async fn mark_ping_read(&self, actor: &Actor, ping_id: &str) -> HouseholdResult<()> {
        let marked = mark_ping_read(
            &*self.database.lock().await,
            ping_id,
            &actor.member.id,
            self.clock.now(),
        )
        .await?;
        if marked == 0 {
            return Err(HouseholdError::NotFound("That ping".into()));
        }
        Ok(())
    }

    pub(crate) async fn someone_here(&self, member_id: &str) -> HouseholdResult<Member> {
        member_in(&*self.database.lock().await, &self.id, member_id)
            .await?
            .filter(|member| member.account_id.is_some())
            .ok_or_else(|| HouseholdError::NotFound("That person".into()))
    }

    async fn someone_else_here(&self, actor: &Actor, member_id: &str) -> HouseholdResult<Member> {
        if member_id == actor.member.id {
            return invalid("To remind yourself, use Remind me.");
        }
        self.someone_here(member_id).await
    }

    async fn check_ping_limits(&self, actor: &Actor, recipient: &Member) -> HouseholdResult<()> {
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let to_this_person = pings_from_to_since(
            &connection,
            &actor.member.id,
            &recipient.id,
            now - Duration::minutes(ONE_PERSON_WINDOW_MINUTES),
        )
        .await?;
        let this_hour =
            pings_from_since(&connection, &actor.member.id, now - Duration::hours(1)).await?;
        if to_this_person >= PINGS_TO_ONE_PERSON_PER_WINDOW {
            return Err(HouseholdError::TooMany(too_many_pings_to(&recipient.name)));
        }
        if this_hour >= PINGS_PER_HOUR {
            return Err(HouseholdError::TooMany(TOO_MANY_PINGS_THIS_HOUR.into()));
        }
        Ok(())
    }
}
