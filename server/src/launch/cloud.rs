use axum::Router;

use crate::app::router_for;
use crate::coordinate::Coordinate;
use crate::platform::clock::SystemClock;
use crate::platform::database::Database;
use crate::platform::location::cloud_location_from_environment;

pub async fn cloud_app() -> Result<Router, String> {
    let location = cloud_location_from_environment()?;
    let database = Database::open(&location)
        .await
        .map_err(|problem| format!("Couldn't open the Turso database: {problem}"))?;
    let coordinate = Coordinate::start(database, SystemClock)
        .await
        .map_err(|problem| problem.to_string())?;
    Ok(router_for(coordinate))
}
