use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::coordinate::Coordinate;
use crate::inventory::model::ItemView;
use crate::inventory::requests::{AmountChange, ItemDraft, PlaceFilter};
use crate::members::access::HouseholdAccess;
use crate::shopping::model::{ShoppingDraft, ShoppingEntry};

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/items", get(list).post(add))
        .route("/api/items/attention", get(attention))
        .route("/api/items/{item_id}", delete(remove))
        .route("/api/items/{item_id}/adjust", post(adjust))
        .route(
            "/api/shopping",
            get(shopping_list).post(add_to_shopping_list),
        )
        .route("/api/shopping/{entry_id}/bought", post(mark_bought))
}

async fn list(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Query(filter): Query<PlaceFilter>,
) -> ApiResult<Vec<ItemView>> {
    Ok(Json(household.items(filter).await?))
}

async fn attention(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<ItemView>> {
    Ok(Json(household.items_needing_attention().await?))
}

async fn add(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<ItemDraft>,
) -> Result<(StatusCode, Json<ItemView>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.add_item(&actor, draft).await?),
    ))
}

async fn adjust(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(item_id): Path<String>,
    Json(amount): Json<AmountChange>,
) -> ApiResult<ItemView> {
    Ok(Json(household.adjust_item(&actor, &item_id, amount).await?))
}

async fn remove(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(item_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.remove_item(&actor, &item_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn shopping_list(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<ShoppingEntry>> {
    Ok(Json(household.shopping_list().await?))
}

async fn add_to_shopping_list(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<ShoppingDraft>,
) -> Result<(StatusCode, Json<ShoppingEntry>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.add_to_shopping_list(&actor, draft).await?),
    ))
}

async fn mark_bought(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(entry_id): Path<String>,
) -> ApiResult<ShoppingEntry> {
    Ok(Json(household.mark_bought(&actor, &entry_id).await?))
}
