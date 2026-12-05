use std::path::{Path, PathBuf};

const DATABASE_FILE: &str = "household.db";
const FILE_ADDRESS: &str = "file:";
const FILE_ADDRESS_NEEDS_PATH: &str =
    "TURSO_DATABASE_URL file: addresses need a path, like file:/data/household.db";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseLocation {
    LocalFile(PathBuf),
    Turso { address: String, token: String },
}

pub fn location_from_settings(
    turso_address: Option<String>,
    turso_token: Option<String>,
    data_folder: &Path,
) -> Result<DatabaseLocation, String> {
    match (filled(turso_address), filled(turso_token)) {
        (Some(address), _) if address.starts_with(FILE_ADDRESS) => file_at(&address),
        (Some(address), Some(token)) => Ok(DatabaseLocation::Turso { address, token }),
        (Some(_), None) => {
            Err("TURSO_DATABASE_URL is set but TURSO_AUTH_TOKEN is missing".to_string())
        }
        _ => Ok(DatabaseLocation::LocalFile(data_folder.join(DATABASE_FILE))),
    }
}

pub fn location_from_environment(data_folder: &Path) -> Result<DatabaseLocation, String> {
    location_from_settings(
        std::env::var("TURSO_DATABASE_URL").ok(),
        std::env::var("TURSO_AUTH_TOKEN").ok(),
        data_folder,
    )
}

const CLOUD_NEEDS_TURSO: &str = "Set TURSO_DATABASE_URL and TURSO_AUTH_TOKEN to your Turso database. See the README's cloud section.";

pub fn cloud_location_from_settings(
    turso_address: Option<String>,
    turso_token: Option<String>,
) -> Result<DatabaseLocation, String> {
    match (filled(turso_address), filled(turso_token)) {
        (Some(address), _) if address.starts_with(FILE_ADDRESS) => file_at(&address),
        (Some(address), Some(token)) => Ok(DatabaseLocation::Turso { address, token }),
        _ => Err(CLOUD_NEEDS_TURSO.to_string()),
    }
}

pub fn cloud_location_from_environment() -> Result<DatabaseLocation, String> {
    cloud_location_from_settings(
        std::env::var("TURSO_DATABASE_URL").ok(),
        std::env::var("TURSO_AUTH_TOKEN").ok(),
    )
}

fn filled(setting: Option<String>) -> Option<String> {
    setting
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn file_at(address: &str) -> Result<DatabaseLocation, String> {
    let path = address.trim_start_matches(FILE_ADDRESS);
    if path.is_empty() {
        return Err(FILE_ADDRESS_NEEDS_PATH.to_string());
    }
    Ok(DatabaseLocation::LocalFile(PathBuf::from(path)))
}
