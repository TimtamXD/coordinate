use std::path::{Path, PathBuf};

const DATABASE_FILE: &str = "household.db";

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

fn filled(setting: Option<String>) -> Option<String> {
    setting
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}
