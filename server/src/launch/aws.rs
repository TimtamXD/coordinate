use axum::Router;
use axum::middleware::from_fn_with_state;

use crate::http::behind_cloudfront::only_visits_through_cloudfront;
use crate::launch::cloud::cloud_app_at;
use crate::launch::cloudfront_hand_off::CloudfrontHandOff;
use crate::platform::location::{DatabaseLocation, cloud_location_from_environment};

const HAND_OFF_SETTING: &str = "COORDINATE_CLOUDFRONT_HAND_OFF";

pub async fn aws_app() -> Result<Router, String> {
    let hand_off = std::env::var(HAND_OFF_SETTING).unwrap_or_default();
    aws_app_at(&cloud_location_from_environment()?, &hand_off).await
}

pub async fn aws_app_at(location: &DatabaseLocation, hand_off: &str) -> Result<Router, String> {
    let hand_off = CloudfrontHandOff::new(hand_off)?;
    let app = cloud_app_at(location).await?;
    Ok(app.layer(from_fn_with_state(hand_off, only_visits_through_cloudfront)))
}
