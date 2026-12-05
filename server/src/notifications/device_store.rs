use libsql::{Connection, Row, params};

use super::model::{BannerReach, DeviceRegistration, PushDevice};
use super::rules::DEVICES_PER_PERSON;
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::fetch_all;

fn device_from_row(row: &Row) -> HouseholdResult<PushDevice> {
    Ok(PushDevice {
        endpoint: row.get(0)?,
        p256dh: row.get(1)?,
        auth: row.get(2)?,
    })
}

fn reach_from_row(row: &Row) -> HouseholdResult<BannerReach> {
    Ok(BannerReach {
        member_id: row.get(0)?,
        gets_banners: row.get::<i64>(1)? > 0,
    })
}

pub async fn remember_device(
    connection: &Connection,
    member_id: &str,
    device: &DeviceRegistration,
    now: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM push_devices WHERE endpoint = ?1",
            params![device.endpoint.as_str()],
        )
        .await?;
    connection
        .execute(
            "INSERT INTO push_devices (id, member_id, endpoint, p256dh, auth, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![new_id(), member_id, device.endpoint.as_str(), device.keys.p256dh.as_str(), device.keys.auth.as_str(), now],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM push_devices WHERE member_id = ?1 AND id NOT IN (SELECT id FROM push_devices WHERE member_id = ?1 ORDER BY created_at DESC, rowid DESC LIMIT ?2)",
            params![member_id, DEVICES_PER_PERSON],
        )
        .await?;
    Ok(())
}

pub async fn forget_device(
    connection: &Connection,
    member_id: &str,
    endpoint: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM push_devices WHERE member_id = ?1 AND endpoint = ?2",
            params![member_id, endpoint],
        )
        .await?;
    Ok(())
}

pub async fn forget_gone_device(connection: &Connection, endpoint: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM push_devices WHERE endpoint = ?1",
            params![endpoint],
        )
        .await?;
    Ok(())
}

pub async fn devices_of(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<Vec<PushDevice>> {
    fetch_all(
        connection,
        "SELECT push_devices.endpoint, push_devices.p256dh, push_devices.auth FROM push_devices JOIN members ON members.id = push_devices.member_id WHERE push_devices.member_id = ?1 AND members.left_at IS NULL AND members.account_id IS NOT NULL",
        params![member_id],
        device_from_row,
    )
    .await
}

pub async fn banner_reach_in(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<BannerReach>> {
    fetch_all(
        connection,
        "SELECT members.id, (SELECT COUNT(*) FROM push_devices WHERE push_devices.member_id = members.id) FROM members WHERE members.household_id = ?1 AND members.left_at IS NULL ORDER BY members.joined_at, members.rowid",
        params![household_id],
        reach_from_row,
    )
    .await
}

pub async fn forget_notifications_of(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM push_devices WHERE member_id = ?1",
            params![member_id],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM reminders WHERE sent_at IS NULL AND (for_member_id = ?1 OR set_by_member_id = ?1)",
            params![member_id],
        )
        .await?;
    Ok(())
}

pub async fn forget_household_notifications(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<()> {
    for statement in [
        "DELETE FROM push_devices WHERE member_id IN (SELECT id FROM members WHERE household_id = ?1)",
        "DELETE FROM notification_settings WHERE member_id IN (SELECT id FROM members WHERE household_id = ?1)",
        "DELETE FROM inbox_seen WHERE member_id IN (SELECT id FROM members WHERE household_id = ?1)",
        "DELETE FROM pings WHERE household_id = ?1",
        "DELETE FROM reminders WHERE household_id = ?1",
    ] {
        connection.execute(statement, params![household_id]).await?;
    }
    Ok(())
}
