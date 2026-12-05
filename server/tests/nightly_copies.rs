mod support;

use std::path::{Path, PathBuf};

use chrono::Duration;
use coordinate::backup::nightly::nightly_copies_folder;
use coordinate::coordinate::Coordinate;
use coordinate::platform::database::Database;
use coordinate::platform::location::DatabaseLocation;
use support::MovableClock;

struct HomeComputer {
    _folder: tempfile::TempDir,
    copies: PathBuf,
    clock: MovableClock,
    coordinate: Coordinate,
}

impl HomeComputer {
    async fn running_coordinate() -> HomeComputer {
        let folder = tempfile::tempdir().expect("folder");
        let database = Database::open(&DatabaseLocation::LocalFile(
            folder.path().join("household.db"),
        ))
        .await
        .expect("database file");
        let clock = MovableClock::at("2026-12-05 02:00");
        let coordinate = Coordinate::start(database, clock.clone())
            .await
            .expect("start");
        let copies = folder.path().join("backups");
        HomeComputer {
            _folder: folder,
            copies,
            clock,
            coordinate,
        }
    }

    async fn night_passes(&self) {
        self.coordinate
            .save_nightly_copy(&self.copies)
            .await
            .expect("nightly copy");
        self.clock.move_on(Duration::days(1));
    }

    fn copies_kept(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.copies)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }
}

fn is_readable_only_by_its_owner(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(file).expect("copy").permissions().mode();
    mode & 0o077 == 0
}

#[tokio::test]
async fn coordinate_at_home_saves_a_dated_copy_of_the_household_each_night() {
    let home = HomeComputer::running_coordinate().await;

    home.night_passes().await;

    assert_eq!(home.copies_kept(), vec!["household-2026-12-05.db"]);
}

#[tokio::test]
async fn a_second_check_on_the_same_day_does_not_make_another_copy() {
    let home = HomeComputer::running_coordinate().await;

    home.coordinate
        .save_nightly_copy(&home.copies)
        .await
        .expect("first");
    home.coordinate
        .save_nightly_copy(&home.copies)
        .await
        .expect("second");

    assert_eq!(home.copies_kept().len(), 1);
}

#[tokio::test]
async fn only_the_fourteen_newest_nightly_copies_are_kept() {
    let home = HomeComputer::running_coordinate().await;

    for _night in 0..16 {
        home.night_passes().await;
    }

    let kept = home.copies_kept();
    assert_eq!(kept.len(), 14);
    assert_eq!(
        kept.first().map(String::as_str),
        Some("household-2026-12-07.db")
    );
}

#[tokio::test]
async fn a_nightly_copy_can_be_opened_as_a_working_household_database() {
    let home = HomeComputer::running_coordinate().await;

    home.night_passes().await;

    let copy = home.copies.join("household-2026-12-05.db");
    let reopened = Database::open(&DatabaseLocation::LocalFile(copy)).await;
    assert!(reopened.is_ok());
}

#[tokio::test]
async fn a_nightly_copy_is_readable_only_by_the_computer_account_running_coordinate() {
    let home = HomeComputer::running_coordinate().await;

    home.night_passes().await;

    assert!(is_readable_only_by_its_owner(
        &home.copies.join("household-2026-12-05.db")
    ));
}

#[test]
fn coordinate_in_the_cloud_makes_no_nightly_copies() {
    let cloud = DatabaseLocation::Turso {
        address: "libsql://our-place.turso.io".into(),
        token: "token".into(),
    };

    let folder = nightly_copies_folder(&cloud);

    assert_eq!(folder, None);
}

#[test]
fn coordinate_at_home_keeps_nightly_copies_beside_the_household_file() {
    let home = DatabaseLocation::LocalFile(PathBuf::from("/home/alex/.coordinate/household.db"));

    let folder = nightly_copies_folder(&home);

    assert_eq!(
        folder,
        Some(PathBuf::from("/home/alex/.coordinate/backups"))
    );
}
