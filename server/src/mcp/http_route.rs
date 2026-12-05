use axum::extract::{Path, State};
use axum::http::header::WWW_AUTHENTICATE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Extension, Json, Router};
use serde_json::Value;

use super::agent_context::AgentContext;
use super::protocol::{PARSE_ERROR, RpcRequest, failure};
use super::session::{answer, client_name};
use crate::coordinate::Coordinate;
use crate::event_log::model::{RequestAttribution, WhoAsked};
use crate::http::caller::Caller;
use crate::http::errors::ApiError;
use crate::http::public_address::mcp_resource_metadata;
use crate::platform::errors::HouseholdError;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/mcp", post(handle_with_header_key))
        .route("/mcp/{key}", post(handle_with_address_key))
}

async fn handle_with_header_key(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    attribution: Option<Extension<RequestAttribution>>,
    headers: HeaderMap,
    body: String,
) -> Result<Response, ApiError> {
    let Some(key) = bearer_from(&headers) else {
        return Ok(sign_in_needed(&headers));
    };
    let reply = respond(coordinate, caller, attribution, &key, &body).await;
    match reply {
        Err(ApiError(HouseholdError::Unauthorised)) => Ok(sign_in_needed(&headers)),
        other => other,
    }
}

fn sign_in_needed(headers: &HeaderMap) -> Response {
    let pointer = format!(
        r#"Bearer resource_metadata="{}""#,
        mcp_resource_metadata(headers)
    );
    (StatusCode::UNAUTHORIZED, [(WWW_AUTHENTICATE, pointer)]).into_response()
}

async fn handle_with_address_key(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    attribution: Option<Extension<RequestAttribution>>,
    Path(key): Path<String>,
    body: String,
) -> Result<Response, ApiError> {
    respond(coordinate, caller, attribution, &key, &body).await
}

async fn respond(
    coordinate: Coordinate,
    caller: Caller,
    attribution: Option<Extension<RequestAttribution>>,
    key: &str,
    body: &str,
) -> Result<Response, ApiError> {
    let access = coordinate.agent_access(key).await?;
    if let Some(Extension(attribution)) = attribution {
        attribution.record(WhoAsked::acting_in(access.household.id(), &access.actor));
    }
    let Ok(request) = serde_json::from_str::<RpcRequest>(body) else {
        return Ok(Json(failure(
            Value::Null,
            PARSE_ERROR,
            "That wasn't a JSON-RPC request",
        ))
        .into_response());
    };
    if let Some(agent_name) = client_name(&request) {
        coordinate.remember_agent(key, &agent_name).await?;
    }
    let context = AgentContext {
        coordinate,
        household: access.household,
        actor: access.actor,
        network: caller.network,
    };
    Ok(match answer(&context, request).await {
        Some(reply) => Json(reply).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    })
}

fn bearer_from(headers: &HeaderMap) -> Option<String> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?;
    value
        .strip_prefix("Bearer ")
        .map(|key| key.trim().to_string())
}
