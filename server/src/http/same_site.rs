use axum::body::Body;
use axum::http::header::AUTHORIZATION;
use axum::http::{Method, Request};
use axum::middleware::Next;
use axum::response::Response;

use super::errors::ApiError;
use crate::platform::errors::HouseholdError;

pub const DASHBOARD_HEADER: &str = "x-coordinate";
const API_PREFIX: &str = "/api/";
const READ_ONLY_METHODS: [Method; 3] = [Method::GET, Method::HEAD, Method::OPTIONS];

pub async fn only_the_dashboard_changes_things(
    request: Request<Body>,
    next: Next,
) -> Result<Response, ApiError> {
    let changes_something = !READ_ONLY_METHODS.contains(request.method());
    let is_from_an_agent = request.headers().contains_key(AUTHORIZATION);
    let is_from_the_dashboard = request.headers().contains_key(DASHBOARD_HEADER);
    if request.uri().path().starts_with(API_PREFIX)
        && changes_something
        && !is_from_an_agent
        && !is_from_the_dashboard
    {
        return Err(HouseholdError::Forbidden(
            "Changes must come from the Coordinate dashboard".into(),
        )
        .into());
    }
    Ok(next.run(request).await)
}
