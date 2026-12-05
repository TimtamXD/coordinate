use libsql::{Connection, Row, params};

use super::model::NotificationSettings;
use super::rules::{DEFAULT_MINUTES_BEFORE_CHORES, DEFAULT_TIME_ZONE};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::fetch_optional;

pub fn default_settings() -> NotificationSettings {
    NotificationSettings {
        pings: true,
        reminders: true,
        quiet_overnight: false,
        minutes_before_chores: DEFAULT_MINUTES_BEFORE_CHORES,
        time_zone: DEFAULT_TIME_ZONE.to_string(),
    }
}

fn settings_from_row(row: &Row) -> HouseholdResult<NotificationSettings> {
    Ok(NotificationSettings {
        pings: row.get::<i64>(0)? == 1,
        reminders: row.get::<i64>(1)? == 1,
        quiet_overnight: row.get::<i64>(2)? == 1,
        minutes_before_chores: u32::try_from(row.get::<i64>(3)?)
            .unwrap_or(DEFAULT_MINUTES_BEFORE_CHORES),
        time_zone: row.get(4)?,
    })
}

pub async fn settings_of(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<NotificationSettings> {
    Ok(fetch_optional(
        connection,
        "SELECT pings, reminders, quiet_overnight, minutes_before_chores, time_zone FROM notification_settings WHERE member_id = ?1",
        params![member_id],
        settings_from_row,
    )
    .await?
    .unwrap_or_else(default_settings))
}

pub async fn save_settings(
    connection: &Connection,
    member_id: &str,
    settings: &NotificationSettings,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO notification_settings (member_id, pings, reminders, quiet_overnight, minutes_before_chores, time_zone) VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT (member_id) DO UPDATE SET pings = ?2, reminders = ?3, quiet_overnight = ?4, minutes_before_chores = ?5, time_zone = ?6",
            params![
                member_id,
                i64::from(settings.pings),
                i64::from(settings.reminders),
                i64::from(settings.quiet_overnight),
                i64::from(settings.minutes_before_chores),
                settings.time_zone.as_str()
            ],
        )
        .await?;
    Ok(())
}
