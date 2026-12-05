use std::path::PathBuf;

use coordinate::platform::location::{
    DatabaseLocation, cloud_location_from_settings, location_from_settings,
};

fn home_data_folder() -> PathBuf {
    PathBuf::from("/home/alex/.coordinate")
}

#[test]
fn without_cloud_settings_the_household_lives_in_a_file_on_this_computer() {
    let location = location_from_settings(None, None, &home_data_folder());

    assert_eq!(
        location,
        Ok(DatabaseLocation::LocalFile(
            home_data_folder().join("household.db")
        ))
    );
}

#[test]
fn with_a_turso_address_and_token_the_household_lives_in_the_cloud_database() {
    let location = location_from_settings(
        Some("libsql://our-place.turso.io".into()),
        Some("secret-token".into()),
        &home_data_folder(),
    );

    assert_eq!(
        location,
        Ok(DatabaseLocation::Turso {
            address: "libsql://our-place.turso.io".into(),
            token: "secret-token".into(),
        })
    );
}

#[test]
fn a_turso_address_without_its_token_is_refused_with_a_clear_message() {
    let location = location_from_settings(
        Some("libsql://our-place.turso.io".into()),
        None,
        &home_data_folder(),
    );

    assert_eq!(
        location,
        Err("TURSO_DATABASE_URL is set but TURSO_AUTH_TOKEN is missing".to_string())
    );
}

#[test]
fn blank_cloud_settings_count_as_not_set() {
    let location = location_from_settings(Some("  ".into()), Some("".into()), &home_data_folder());

    assert!(matches!(location, Ok(DatabaseLocation::LocalFile(_))));
}

#[test]
fn in_the_cloud_a_missing_turso_database_is_a_clear_error_not_a_throwaway_file() {
    let location = cloud_location_from_settings(None, None);

    assert_eq!(
        location,
        Err("Set TURSO_DATABASE_URL and TURSO_AUTH_TOKEN to your Turso database. See the README's cloud section.".to_string())
    );
}

#[test]
fn in_the_cloud_the_turso_settings_choose_the_database() {
    let location = cloud_location_from_settings(
        Some("libsql://our-place.turso.io".into()),
        Some("secret-token".into()),
    );

    assert_eq!(
        location,
        Ok(DatabaseLocation::Turso {
            address: "libsql://our-place.turso.io".into(),
            token: "secret-token".into()
        })
    );
}
