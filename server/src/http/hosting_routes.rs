use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use super::auth::InHousehold;
use crate::coordinate::Coordinate;
use crate::hosting::model::RegionAdvice;

pub fn routes() -> Router<Coordinate> {
    Router::new().route("/api/hosting/region", get(region))
}

async fn region(
    State(coordinate): State<Coordinate>,
    InHousehold(_): InHousehold,
) -> Json<Option<RegionAdvice>> {
    Json(coordinate.region_advice())
}
