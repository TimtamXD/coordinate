use std::fs;
use std::path::{Path, PathBuf};

use libsql::params;

use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::location::DatabaseLocation;

pub const NIGHTLY_COPIES_KEPT: usize = 14;
const COPIES_FOLDER: &str = "backups";
const COPY_PREFIX: &str = "household-";
const COPY_EXTENSION: &str = ".db";

pub fn nightly_copies_folder(location: &DatabaseLocation) -> Option<PathBuf> {
    match location {
        DatabaseLocation::LocalFile(file) => {
            Some(file.parent().unwrap_or(Path::new(".")).join(COPIES_FOLDER))
        }
        DatabaseLocation::Turso { .. } => None,
    }
}

fn file_problem(problem: std::io::Error) -> HouseholdError {
    HouseholdError::Corrupt(format!("nightly copy: {problem}"))
}

fn is_nightly_copy(name: &str) -> bool {
    name.starts_with(COPY_PREFIX) && name.ends_with(COPY_EXTENSION)
}

fn keep_only_the_newest(folder: &Path) -> HouseholdResult<()> {
    let mut copies: Vec<PathBuf> = fs::read_dir(folder)
        .map_err(file_problem)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(is_nightly_copy)
        })
        .collect();
    copies.sort();
    let too_many = copies.len().saturating_sub(NIGHTLY_COPIES_KEPT);
    for old_copy in copies.into_iter().take(too_many) {
        fs::remove_file(old_copy).map_err(file_problem)?;
    }
    Ok(())
}

#[cfg(unix)]
fn readable_only_by_this_account(path: &Path) -> HouseholdResult<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(file_problem)
}

#[cfg(not(unix))]
fn readable_only_by_this_account(_path: &Path) -> HouseholdResult<()> {
    Ok(())
}

impl Coordinate {
    pub async fn save_nightly_copy(&self, folder: &Path) -> HouseholdResult<()> {
        let day = self.clock.now().format("%Y-%m-%d");
        let copy = folder.join(format!("{COPY_PREFIX}{day}{COPY_EXTENSION}"));
        if copy.exists() {
            return Ok(());
        }
        fs::create_dir_all(folder).map_err(file_problem)?;
        self.database
            .lock()
            .await
            .execute("VACUUM INTO ?1", params![copy.to_string_lossy().to_string()])
            .await?;
        readable_only_by_this_account(&copy)?;
        keep_only_the_newest(folder)
    }
}
