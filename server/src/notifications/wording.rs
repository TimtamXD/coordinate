use chrono::NaiveDateTime;

use super::model::Notice;

const TODAY_PAGE: &str = "/";
const CHORES_PAGE: &str = "/chores";
const NOTIFICATIONS_PAGE: &str = "/notifications";
pub const TOO_MANY_PINGS_THIS_HOUR: &str =
    "That’s a lot of pings this hour. You can send more in a little while.";

pub fn ping_notice(ping_id: &str, sender_name: &str, message: &str) -> Notice {
    Notice {
        title: sender_name.to_string(),
        body: message.to_string(),
        url: TODAY_PAGE.to_string(),
        tag: format!("ping-{ping_id}"),
    }
}

pub fn reminder_notice(
    reminder_id: &str,
    set_by_someone_else: Option<&str>,
    message: &str,
) -> Notice {
    Notice {
        title: match set_by_someone_else {
            Some(setter) => format!("Reminder from {setter}"),
            None => "Reminder".to_string(),
        },
        body: message.to_string(),
        url: TODAY_PAGE.to_string(),
        tag: format!("reminder-{reminder_id}"),
    }
}

pub fn chore_notice(
    chore_id: &str,
    title: &str,
    starts_at: NaiveDateTime,
    minutes_before: u32,
) -> Notice {
    let when = match minutes_before {
        0 => "now".to_string(),
        60 => "in 1 hour".to_string(),
        minutes => format!("in {minutes} min"),
    };
    Notice {
        title: format!("{title} {when}"),
        body: format!("Your chore at {}", starts_at.format("%-I:%M %P")),
        url: CHORES_PAGE.to_string(),
        tag: format!("chore-{chore_id}"),
    }
}

pub fn test_notice() -> Notice {
    Notice {
        title: "Coordinate".to_string(),
        body: "Banners work on this device.".to_string(),
        url: NOTIFICATIONS_PAGE.to_string(),
        tag: "test".to_string(),
    }
}

pub fn too_many_pings_to(name: &str) -> String {
    format!(
        "{name}’s had a few pings in the last 10 minutes. You can send again in a few minutes, or give them a call."
    )
}
