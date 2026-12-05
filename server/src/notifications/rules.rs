use chrono::{DateTime, NaiveDateTime, TimeZone, Timelike, Utc};
use chrono_tz::Tz;

use crate::platform::errors::{HouseholdResult, invalid};
use crate::platform::text::cleaned_message;

pub const LONGEST_PING_CHARACTERS: usize = 140;
pub const PINGS_TO_ONE_PERSON_PER_WINDOW: i64 = 3;
pub const ONE_PERSON_WINDOW_MINUTES: i64 = 10;
pub const PINGS_PER_HOUR: i64 = 20;
pub const UPCOMING_REMINDERS_PER_PERSON: i64 = 50;
pub const DEVICES_PER_PERSON: i64 = 10;
pub const RECENT_PING_DAYS: i64 = 7;
pub const KEPT_FOR_DAYS: i64 = 30;
pub const LATE_REMINDER_HOURS: i64 = 12;
pub const CHORE_REMINDER_GRACE_MINUTES: i64 = 30;
pub const CHECK_AT_MOST_EVERY_SECONDS: i64 = 20;
pub const CHORE_REMINDER_CHOICES: [u32; 4] = [0, 15, 30, 60];
pub const DEFAULT_MINUTES_BEFORE_CHORES: u32 = 15;
pub const DEFAULT_TIME_ZONE: &str = "UTC";
const QUIET_FROM_HOUR: u32 = 22;
const QUIET_UNTIL_HOUR: u32 = 7;
const LONGEST_ENDPOINT: usize = 1024;
const PUSH_SERVICES: [&str; 4] = [
    "fcm.googleapis.com",
    "push.apple.com",
    "push.services.mozilla.com",
    "notify.windows.com",
];
const READABLE_TIMES: [&str; 3] = ["%Y-%m-%dT%H:%M", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%d %H:%M"];

pub fn cleaned_ping(message: &str) -> HouseholdResult<String> {
    cleaned_message(message, LONGEST_PING_CHARACTERS, "140 characters at most.")
}

pub fn time_zone_named(name: &str) -> HouseholdResult<Tz> {
    name.parse::<Tz>()
        .or_else(|_| invalid("That time zone isn't one Coordinate knows."))
}

pub fn checked_chore_minutes(minutes: u32) -> HouseholdResult<u32> {
    if CHORE_REMINDER_CHOICES.contains(&minutes) {
        Ok(minutes)
    } else {
        invalid("Choose 0, 15, 30 or 60 minutes before.")
    }
}

pub fn is_quiet_overnight(now: DateTime<Utc>, time_zone: Tz) -> bool {
    let hour = now.with_timezone(&time_zone).hour();
    !(QUIET_UNTIL_HOUR..QUIET_FROM_HOUR).contains(&hour)
}

pub fn moment_in_zone(local: NaiveDateTime, time_zone: Tz) -> HouseholdResult<DateTime<Utc>> {
    match time_zone.from_local_datetime(&local).earliest() {
        Some(moment) => Ok(moment.with_timezone(&Utc)),
        None => invalid("That time doesn't exist there because the clocks change. Pick another."),
    }
}

pub fn reminder_moment(at: &str, time_zone: Tz) -> HouseholdResult<DateTime<Utc>> {
    if let Ok(moment) = DateTime::parse_from_rfc3339(at.trim()) {
        return Ok(moment.with_timezone(&Utc));
    }
    let local = READABLE_TIMES
        .iter()
        .find_map(|format| NaiveDateTime::parse_from_str(at.trim(), format).ok());
    match local {
        Some(local) => moment_in_zone(local, time_zone),
        None => invalid("Give the time like 2026-12-05T18:00."),
    }
}

pub fn is_push_service(endpoint: &str) -> bool {
    let Ok(address) = endpoint.parse::<http::Uri>() else {
        return false;
    };
    let host = address.host().unwrap_or_default();
    endpoint.len() <= LONGEST_ENDPOINT
        && address.scheme_str() == Some("https")
        && address.port().is_none()
        && PUSH_SERVICES
            .iter()
            .any(|service| host == *service || host.ends_with(&format!(".{service}")))
}
