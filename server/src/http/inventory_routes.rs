use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::auth::SignedIn;
use super::errors::{ApiError, ApiResult};
use crate::household::Household;
use crate::inventory::model::ItemView;
use crate::inventory::requests::{AmountChange, ItemDraft, PlaceFilter};
use crate::shopping::model::{ShoppingDraft, ShoppingEntry};

pub fn routes() -> Router<Household> {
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
    State(household): State<Household>,
    _signed_in: SignedIn,
    Query(filter): Query<PlaceFilter>,
) -> ApiResult<Vec<ItemView>> {
    Ok(Json(household.items(filter).await?))
}

async fn attention(
    State(household): State<Household>,
    _signed_in: SignedIn,
) -> ApiResult<Vec<ItemView>> {
    Ok(Json(household.items_needing_attention().await?))
}

async fn add(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
    Json(draft): Json<ItemDraft>,
) -> Result<(StatusCode, Json<ItemView>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.add_item(&actor, draft).await?),
    ))
}

async fn adjust(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
    Path(item_id): Path<String>,
    Json(amount): Json<AmountChange>,
) -> ApiResult<ItemView> {
    Ok(Json(household.adjust_item(&actor, &item_id, amount).await?))
}

async fn remove(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
    Path(item_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.remove_item(&actor, &item_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn shopping_list(
    State(household): State<Household>,
    _signed_in: SignedIn,
) -> ApiResult<Vec<ShoppingEntry>> {
    Ok(Json(household.shopping_list().await?))
}

async fn add_to_shopping_list(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
    Json(draft): Json<ShoppingDraft>,
) -> Result<(StatusCode, Json<ShoppingEntry>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.add_to_shopping_list(&actor, draft).await?),
    ))
}

async fn mark_bought(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
    Path(entry_id): Path<String>,
) -> ApiResult<ShoppingEntry> {
    Ok(Json(household.mark_bought(&actor, &entry_id).await?))
}
