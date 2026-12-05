use axum::Router;

use crate::app::router_for;
use crate::billing::stripe::Billing;
use crate::coordinate::Coordinate;
use crate::platform::clock::SystemClock;
use crate::platform::database::Database;
use crate::platform::location::{DatabaseLocation, cloud_location_from_environment};

pub async fn cloud_app() -> Result<Router, String> {
    cloud_app_at(&cloud_location_from_environment()?).await
}

pub async fn cloud_app_at(location: &DatabaseLocation) -> Result<Router, String> {
    cloud_app_with(location, None).await
}

pub async fn cloud_app_with(
    location: &DatabaseLocation,
    billing: Option<Billing>,
) -> Result<Router, String> {
    let database = Database::open(location)
        .await
        .map_err(|problem| format!("Couldn't open the Turso database: {problem}"))?;
    let coordinate = Coordinate::start(database, SystemClock)
        .await
        .map_err(|problem| problem.to_string())?;
    Ok(router_for(match billing {
        Some(billing) => coordinate.with_billing(billing),
        None => coordinate,
    }))
}
