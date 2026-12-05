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
use crate::http::public_address::{MCP_PATH, invite_path, resource_metadata_for};
use crate::http::web_assets::serve_dashboard;
use crate::platform::errors::HouseholdError;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/mcp", post(handle_with_header_key))
        .route("/mcp/{key}", post(handle_with_address_key))
        .route(
            "/i/{token}",
            post(handle_at_invite_address).get(serve_dashboard),
        )
}

struct McpCall {
    coordinate: Coordinate,
    caller: Caller,
    attribution: Option<Extension<RequestAttribution>>,
    headers: HeaderMap,
    body: String,
}

async fn handle_with_header_key(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    attribution: Option<Extension<RequestAttribution>>,
    headers: HeaderMap,
    body: String,
) -> Result<Response, ApiError> {
    let call = McpCall {
        coordinate,
        caller,
        attribution,
        headers,
        body,
    };
    handle_with_bearer(call, MCP_PATH).await
}

async fn handle_at_invite_address(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    attribution: Option<Extension<RequestAttribution>>,
    Path(token): Path<String>,
    headers: HeaderMap,
    body: String,
) -> Result<Response, ApiError> {
    let call = McpCall {
        coordinate,
        caller,
        attribution,
        headers,
        body,
    };
    handle_with_bearer(call, &invite_path(&token)).await
}

async fn handle_with_bearer(call: McpCall, resource_path: &str) -> Result<Response, ApiError> {
    let Some(key) = bearer_from(&call.headers) else {
        return Ok(sign_in_needed(&call.headers, resource_path));
    };
    let reply = respond(
        call.coordinate,
        call.caller,
        call.attribution,
        &key,
        &call.body,
    )
    .await;
    match reply {
        Err(ApiError(HouseholdError::Unauthorised)) => {
            Ok(sign_in_needed(&call.headers, resource_path))
        }
        other => other,
    }
}

fn sign_in_needed(headers: &HeaderMap, resource_path: &str) -> Response {
    let pointer = format!(
        r#"Bearer resource_metadata="{}""#,
        resource_metadata_for(headers, resource_path)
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
