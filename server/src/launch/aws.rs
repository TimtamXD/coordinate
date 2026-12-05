use axum::Router;
use axum::middleware::from_fn_with_state;

use crate::http::behind_cloudfront::only_visits_through_cloudfront;
use std::sync::Arc;

use crate::billing::model::BillingSettings;
use crate::billing::stripe::Billing;
use crate::billing::stripe_api::StripeApi;
use crate::launch::cloud::cloud_app_with;
use crate::launch::cloudfront_hand_off::CloudfrontHandOff;
use crate::platform::location::{DatabaseLocation, cloud_location_from_environment};

const HAND_OFF_SETTING: &str = "COORDINATE_CLOUDFRONT_HAND_OFF";

pub async fn aws_app() -> Result<Router, String> {
    let hand_off = std::env::var(HAND_OFF_SETTING).unwrap_or_default();
    let billing = BillingSettings::from_environment()?.map(|settings| {
        let stripe = StripeApi::new(&settings.secret_key);
        Billing::new(settings, Arc::new(stripe))
    });
    aws_app_with(&cloud_location_from_environment()?, &hand_off, billing).await
}

pub async fn aws_app_at(location: &DatabaseLocation, hand_off: &str) -> Result<Router, String> {
    aws_app_with(location, hand_off, None).await
}

pub async fn aws_app_with(
    location: &DatabaseLocation,
    hand_off: &str,
    billing: Option<Billing>,
) -> Result<Router, String> {
    let hand_off = CloudfrontHandOff::new(hand_off)?;
    let app = cloud_app_with(location, billing).await?;
    Ok(app.layer(from_fn_with_state(hand_off, only_visits_through_cloudfront)))
}
