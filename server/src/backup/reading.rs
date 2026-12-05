use serde_json::Value;

use super::export::{BACKUP_FORMAT, BACKUP_VERSION};
use super::model::Backup;
use crate::platform::errors::{HouseholdError, HouseholdResult};

pub const LARGEST_BACKUP_BYTES: usize = 25 * 1024 * 1024;
pub const MOST_THINGS_PER_LIST: usize = 5000;
const NOT_A_BACKUP: &str = "not_a_backup";
const NEWER_BACKUP: &str = "newer_backup";
const NOT_A_BACKUP_MESSAGE: &str = "That file isn't a Coordinate backup. Nothing was changed. Choose the .json file from Download backup.";
const NEWER_BACKUP_MESSAGE: &str = "This backup is from a newer Coordinate. Nothing was changed. Ask whoever set up Coordinate to update it, then try again.";
const TOO_MANY_MESSAGE: &str = "This backup holds more than 5,000 things in one list, which is more than a household backup can. Nothing was changed.";

fn unusable(code: &'static str, message: &str) -> HouseholdError {
    HouseholdError::Unusable {
        code,
        message: message.into(),
    }
}

pub fn backup_from_bytes(bytes: &[u8]) -> HouseholdResult<Backup> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|_| unusable(NOT_A_BACKUP, NOT_A_BACKUP_MESSAGE))?;
    backup_from_value(value)
}

pub fn backup_from_value(value: Value) -> HouseholdResult<Backup> {
    if value.get("format").and_then(Value::as_str) != Some(BACKUP_FORMAT) {
        return Err(unusable(NOT_A_BACKUP, NOT_A_BACKUP_MESSAGE));
    }
    let version = value.get("version").and_then(Value::as_u64).unwrap_or(0);
    if version == 0 {
        return Err(unusable(NOT_A_BACKUP, NOT_A_BACKUP_MESSAGE));
    }
    if version > u64::from(BACKUP_VERSION) {
        return Err(unusable(NEWER_BACKUP, NEWER_BACKUP_MESSAGE));
    }
    let backup: Backup =
        serde_json::from_value(value).map_err(|_| unusable(NOT_A_BACKUP, NOT_A_BACKUP_MESSAGE))?;
    let biggest_list = [
        backup.chores.len(),
        backup.fridge_and_house.len(),
        backup.shopping.len(),
    ]
    .into_iter()
    .max()
    .unwrap_or(0);
    if biggest_list > MOST_THINGS_PER_LIST {
        return Err(unusable(NOT_A_BACKUP, TOO_MANY_MESSAGE));
    }
    Ok(backup)
}
