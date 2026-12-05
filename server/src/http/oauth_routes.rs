use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, PRAGMA};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Form, Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

use super::auth::InHousehold;
use super::caller::Caller;
use super::errors::{ApiError, ApiResult};
use super::public_address::{MCP_PATH, invite_path, public_origin};
use super::session_cookie::SignedInAccount;
use crate::coordinate::Coordinate;
use crate::households::management::require_dashboard;
use crate::oauth::model::{
    AppRegistration, Approval, Approved, ConnectedApp, ConsentDetails, OAuthProblem, TokenRequest,
};
use crate::oauth::service::OAuthOutcome;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route(
            "/.well-known/oauth-protected-resource",
            get(protected_resource),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(protected_resource),
        )
        .route(
            "/.well-known/oauth-protected-resource/i/{token}",
            get(invite_resource),
        )
        .route(
            "/.well-known/oauth-authorization-server",
            get(authorization_server),
        )
        .route("/oauth/register", post(register))
        .route("/oauth/token", post(token))
        .route("/api/oauth/client", get(consent_details))
        .route("/api/oauth/approve", post(approve))
        .route("/api/oauth/connections", get(connected_apps))
        .route("/api/oauth/connections/{connection_id}", delete(disconnect))
}

async fn protected_resource(headers: HeaderMap) -> Json<Value> {
    resource_described(&headers, MCP_PATH)
}

async fn invite_resource(headers: HeaderMap, Path(token): Path<String>) -> Json<Value> {
    resource_described(&headers, &invite_path(&token))
}

fn resource_described(headers: &HeaderMap, resource_path: &str) -> Json<Value> {
    let origin = public_origin(headers);
    Json(json!({
        "resource": format!("{origin}{resource_path}"),
        "authorization_servers": [origin],
        "bearer_methods_supported": ["header"],
        "resource_name": "Coordinate",
    }))
}

async fn authorization_server(headers: HeaderMap) -> Json<Value> {
    let origin = public_origin(&headers);
    Json(json!({
        "issuer": origin,
        "authorization_endpoint": format!("{origin}/oauth/authorize"),
        "token_endpoint": format!("{origin}/oauth/token"),
        "registration_endpoint": format!("{origin}/oauth/register"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
    }))
}

fn oauth_answer<T: serde::Serialize>(
    success: StatusCode,
    outcome: Result<T, OAuthOutcome>,
) -> Response {
    match outcome {
        Ok(answer) => (
            success,
            [(CACHE_CONTROL, "no-store"), (PRAGMA, "no-cache")],
            Json(answer),
        )
            .into_response(),
        Err(OAuthOutcome::Problem(problem)) => {
            let status = if problem == OAuthProblem::SlowDown {
                StatusCode::TOO_MANY_REQUESTS
            } else {
                StatusCode::BAD_REQUEST
            };
            (status, Json(json!({"error": problem.code()}))).into_response()
        }
        Err(OAuthOutcome::Failed(error)) => ApiError::from(error).into_response(),
    }
}

async fn register(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    Json(registration): Json<AppRegistration>,
) -> Response {
    oauth_answer(
        StatusCode::CREATED,
        coordinate.register_app(&caller.network, registration).await,
    )
}

async fn token(
    State(coordinate): State<Coordinate>,
    Form(request): Form<TokenRequest>,
) -> Response {
    oauth_answer(StatusCode::OK, coordinate.hand_out_tokens(request).await)
}

#[derive(Deserialize)]
struct ConsentQuery {
    client_id: String,
    redirect_uri: String,
}

async fn consent_details(
    State(coordinate): State<Coordinate>,
    _signed_in: SignedInAccount,
    Query(query): Query<ConsentQuery>,
) -> ApiResult<ConsentDetails> {
    Ok(Json(
        coordinate
            .consent_details(&query.client_id, &query.redirect_uri)
            .await?,
    ))
}

async fn approve(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
    Json(approval): Json<Approval>,
) -> ApiResult<Approved> {
    Ok(Json(
        coordinate.approve_app(&signed_in.account, approval).await?,
    ))
}

async fn connected_apps(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
) -> ApiResult<Vec<ConnectedApp>> {
    require_dashboard(&access.actor)?;
    Ok(Json(coordinate.connected_apps(&access.actor).await?))
}

async fn disconnect(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Path(connection_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_dashboard(&access.actor)?;
    coordinate
        .disconnect_app(&access.actor, &connection_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
