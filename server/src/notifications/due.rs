use chrono::{DateTime, Duration, Utc};
use libsql::params;

use super::delivery::{deliver, held_back};
use super::model::{Reach, Reminder};
use super::reminder_store::{
    claim_chore_reminder, claim_reminder, due_reminders, forget_old_notifications,
};
use super::rules::{
    CHECK_AT_MOST_EVERY_SECONDS, CHORE_REMINDER_GRACE_MINUTES, KEPT_FOR_DAYS, LATE_REMINDER_HOURS,
    moment_in_zone, time_zone_named,
};
use super::settings_store::settings_of;
use super::wording::{chore_notice, reminder_notice};
use crate::chores::model::Chore;
use crate::coordinate::Coordinate;
use crate::platform::errors::HouseholdResult;
use crate::platform::records::{RecordKind, load_everywhere};
use crate::platform::rows::stored_time;

const LAST_CHECK_SETTING: &str = "reminders_checked_at";
const NEVER: &str = "0";

impl Coordinate {
    pub async fn send_due_reminders_or_say_why(&self) {
        if let Err(problem) = self.send_due_reminders().await {
            eprintln!("Couldn't send due reminders: {problem}");
        }
    }

    pub async fn send_due_reminders(&self) -> HouseholdResult<()> {
        let now = self.clock.now_utc();
        if !self.claim_this_check(now).await? {
            return Ok(());
        }
        let reminders = due_reminders(&*self.database.lock().await, now).await?;
        for reminder in reminders {
            self.send_reminder(&reminder, now).await?;
        }
        let chores: Vec<Chore> =
            load_everywhere(&*self.database.lock().await, RecordKind::Chore).await?;
        for chore in chores {
            self.send_chore_reminder(&chore, now).await?;
        }
        forget_old_notifications(
            &*self.database.lock().await,
            now - Duration::days(KEPT_FOR_DAYS),
            self.clock.now() - Duration::days(KEPT_FOR_DAYS),
        )
        .await
    }

    async fn claim_this_check(&self, now: DateTime<Utc>) -> HouseholdResult<bool> {
        let connection = self.database.lock().await;
        connection
            .execute(
                "INSERT OR IGNORE INTO settings (name, value) VALUES (?1, ?2)",
                params![LAST_CHECK_SETTING, NEVER],
            )
            .await?;
        let latest_allowed =
            stored_time((now - Duration::seconds(CHECK_AT_MOST_EVERY_SECONDS)).naive_utc());
        let claimed = connection
            .execute(
                "UPDATE settings SET value = ?1 WHERE name = ?2 AND value <= ?3",
                params![
                    stored_time(now.naive_utc()),
                    LAST_CHECK_SETTING,
                    latest_allowed
                ],
            )
            .await?;
        Ok(claimed == 1)
    }

    async fn send_reminder(&self, reminder: &Reminder, now: DateTime<Utc>) -> HouseholdResult<()> {
        let settings = settings_of(&*self.database.lock().await, &reminder.for_member_id).await?;
        let is_too_late = now - reminder.due_at > Duration::hours(LATE_REMINDER_HOURS);
        let hold = if is_too_late {
            Some(Reach::InApp)
        } else {
            held_back(&settings, settings.reminders, now)
        };
        if hold == Some(Reach::Quiet)
            || !claim_reminder(&*self.database.lock().await, &reminder.id, now).await?
            || hold.is_some()
        {
            return Ok(());
        }
        let set_by_someone_else = (reminder.set_by_member_id != reminder.for_member_id)
            .then_some(reminder.set_by_name.as_str());
        let notice = reminder_notice(&reminder.id, set_by_someone_else, &reminder.message);
        deliver(&self.database, &self.push, &reminder.for_member_id, &notice).await?;
        Ok(())
    }

    async fn send_chore_reminder(&self, chore: &Chore, now: DateTime<Utc>) -> HouseholdResult<()> {
        let (Some(member_id), Some(starts_at), None) =
            (&chore.assignee_id, chore.starts_at, chore.done_at)
        else {
            return Ok(());
        };
        let settings = settings_of(&*self.database.lock().await, member_id).await?;
        let time_zone = time_zone_named(&settings.time_zone).unwrap_or(chrono_tz::UTC);
        let Ok(starts) = moment_in_zone(starts_at, time_zone) else {
            return Ok(());
        };
        let remind_at = starts - Duration::minutes(i64::from(settings.minutes_before_chores));
        let is_due =
            remind_at <= now && now < starts + Duration::minutes(CHORE_REMINDER_GRACE_MINUTES);
        let hold = held_back(&settings, settings.reminders, now);
        if !is_due
            || hold == Some(Reach::Quiet)
            || !claim_chore_reminder(
                &*self.database.lock().await,
                &chore.id,
                starts_at,
                member_id,
                now,
            )
            .await?
            || hold.is_some()
        {
            return Ok(());
        }
        let notice = chore_notice(
            &chore.id,
            &chore.title,
            starts_at,
            settings.minutes_before_chores,
        );
        deliver(&self.database, &self.push, member_id, &notice).await?;
        Ok(())
    }
}
