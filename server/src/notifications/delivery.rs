use chrono::{DateTime, Utc};

use super::device_store::{devices_of, forget_gone_device};
use super::model::{Notice, NotificationSettings, Reach};
use super::push::{Push, PushOutcome};
use super::rules::{is_quiet_overnight, time_zone_named};
use crate::platform::database::Database;
use crate::platform::errors::HouseholdResult;

pub fn held_back(
    settings: &NotificationSettings,
    wanted: bool,
    now: DateTime<Utc>,
) -> Option<Reach> {
    if !wanted {
        return Some(Reach::InApp);
    }
    let time_zone = time_zone_named(&settings.time_zone).unwrap_or(chrono_tz::UTC);
    if settings.quiet_overnight && is_quiet_overnight(now, time_zone) {
        return Some(Reach::Quiet);
    }
    None
}

pub async fn deliver(
    database: &Database,
    push: &Push,
    member_id: &str,
    notice: &Notice,
) -> HouseholdResult<Reach> {
    let devices = devices_of(&*database.lock().await, member_id).await?;
    let mut delivered = 0;
    for device in devices {
        match push.send(&device, notice).await? {
            PushOutcome::Delivered => delivered += 1,
            PushOutcome::Gone => {
                forget_gone_device(&*database.lock().await, &device.endpoint).await?
            }
            PushOutcome::Failed => {}
        }
    }
    Ok(if delivered > 0 {
        Reach::Banner
    } else {
        Reach::InApp
    })
}
