use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::billing::model::{BillingView, PlanChoice, StripePage};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;

const STRIPE_SIGNATURE: &str = "stripe-signature";
pub const STRIPE_WEBHOOK_PATH: &str = "/stripe/webhook";
const LARGEST_STRIPE_MESSAGE_BYTES: usize = 256 * 1024;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/billing", get(plan))
        .route("/api/billing/checkout", post(checkout))
        .route("/api/billing/manage", post(manage))
        .route(
            STRIPE_WEBHOOK_PATH,
            post(from_stripe).layer(axum::extract::DefaultBodyLimit::max(
                LARGEST_STRIPE_MESSAGE_BYTES,
            )),
        )
}

async fn plan(
    State(coordinate): State<Coordinate>,
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<BillingView> {
    Ok(Json(coordinate.billing_view(household.id(), &actor).await?))
}

async fn checkout(
    State(coordinate): State<Coordinate>,
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(choice): Json<PlanChoice>,
) -> ApiResult<StripePage> {
    Ok(Json(
        coordinate
            .start_checkout(household.id(), &actor, choice.plan)
            .await?,
    ))
}

async fn manage(
    State(coordinate): State<Coordinate>,
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<StripePage> {
    Ok(Json(
        coordinate.manage_billing(household.id(), &actor).await?,
    ))
}

async fn from_stripe(
    State(coordinate): State<Coordinate>,
    headers: HeaderMap,
    payload: Bytes,
) -> Result<StatusCode, ApiError> {
    let signature = headers
        .get(STRIPE_SIGNATURE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    coordinate.hear_from_stripe(&payload, signature).await?;
    Ok(StatusCode::OK)
}
