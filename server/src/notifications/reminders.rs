use super::model::{Reminder, ReminderDraft};
use super::reminder_store::{
    NewReminder, insert_reminder, reminder_with_id, set_cancelled, upcoming_reminders_of,
    waiting_reminders_set_by,
};
use super::rules::{UPCOMING_REMINDERS_PER_PERSON, cleaned_ping, reminder_moment, time_zone_named};
use super::settings_store::settings_of;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;

impl Household {
    pub async fn set_reminder(
        &self,
        actor: &Actor,
        draft: ReminderDraft,
    ) -> HouseholdResult<Reminder> {
        let message = cleaned_ping(&draft.message)?;
        let for_member_id = draft
            .for_member_id
            .unwrap_or_else(|| actor.member.id.clone());
        self.someone_here(&for_member_id).await?;
        let connection = self.database.lock().await;
        let setters_zone =
            time_zone_named(&settings_of(&connection, &actor.member.id).await?.time_zone)?;
        let due_at = reminder_moment(&draft.at, setters_zone)?;
        if due_at < self.clock.now_utc() {
            return invalid("That time has passed. Pick a time from now on.");
        }
        if waiting_reminders_set_by(&connection, &actor.member.id).await?
            >= UPCOMING_REMINDERS_PER_PERSON
        {
            return Err(HouseholdError::TooMany(
                "You have 50 reminders coming up. Cancel some before setting more.".into(),
            ));
        }
        let reminder_id = new_id();
        insert_reminder(
            &connection,
            NewReminder {
                id: &reminder_id,
                household_id: &self.id,
                set_by_member_id: &actor.member.id,
                for_member_id: &for_member_id,
                message: &message,
                due_at,
                created_at: self.clock.now(),
            },
        )
        .await?;
        self.visible_reminder(&connection, actor, &reminder_id)
            .await
    }

    pub async fn upcoming_reminders(&self, actor: &Actor) -> HouseholdResult<Vec<Reminder>> {
        upcoming_reminders_of(&*self.database.lock().await, &actor.member.id).await
    }

    pub async fn cancel_reminder(&self, actor: &Actor, reminder_id: &str) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        self.visible_reminder(&connection, actor, reminder_id)
            .await?;
        set_cancelled(&connection, reminder_id, Some(self.clock.now())).await
    }

    pub async fn restore_reminder(
        &self,
        actor: &Actor,
        reminder_id: &str,
    ) -> HouseholdResult<Reminder> {
        let connection = self.database.lock().await;
        self.visible_reminder(&connection, actor, reminder_id)
            .await?;
        set_cancelled(&connection, reminder_id, None).await?;
        self.visible_reminder(&connection, actor, reminder_id).await
    }

    async fn visible_reminder(
        &self,
        connection: &libsql::Connection,
        actor: &Actor,
        reminder_id: &str,
    ) -> HouseholdResult<Reminder> {
        reminder_with_id(connection, reminder_id, &actor.member.id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That reminder".into()))
    }
}
