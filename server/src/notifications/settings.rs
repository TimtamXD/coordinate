use super::model::{NotificationSettings, SettingsChange};
use super::rules::{checked_chore_minutes, time_zone_named};
use super::settings_store::{save_settings, settings_of};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

impl Household {
    pub async fn notification_settings(
        &self,
        actor: &Actor,
    ) -> HouseholdResult<NotificationSettings> {
        settings_of(&*self.database.lock().await, &actor.member.id).await
    }

    pub async fn change_notification_settings(
        &self,
        actor: &Actor,
        change: SettingsChange,
    ) -> HouseholdResult<NotificationSettings> {
        let connection = self.database.lock().await;
        let mut settings = settings_of(&connection, &actor.member.id).await?;
        if let Some(minutes) = change.minutes_before_chores {
            settings.minutes_before_chores = checked_chore_minutes(minutes)?;
        }
        if let Some(time_zone) = change.time_zone {
            settings.time_zone = time_zone_named(&time_zone)?.name().to_string();
        }
        settings.pings = change.pings.unwrap_or(settings.pings);
        settings.reminders = change.reminders.unwrap_or(settings.reminders);
        settings.quiet_overnight = change.quiet_overnight.unwrap_or(settings.quiet_overnight);
        save_settings(&connection, &actor.member.id, &settings).await?;
        Ok(settings)
    }
}
