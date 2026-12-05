use std::time::Instant;

use axum::extract::{MatchedPath, Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::coordinate::Coordinate;
use crate::event_log::labels::label_for_status;
use crate::event_log::model::{EventKind, NewEvent, ProblemLabel, RequestAttribution};

pub async fn log_each_request(
    State(coordinate): State<Coordinate>,
    mut request: Request,
    next: Next,
) -> Response {
    let Some(route) = request.extensions().get::<MatchedPath>().cloned() else {
        return next.run(request).await;
    };
    let name = format!("{} {}", request.method(), route.as_str());
    let attribution = RequestAttribution::default();
    request.extensions_mut().insert(attribution.clone());
    let started = Instant::now();
    let response = next.run(request).await;
    let status = response.status().as_u16();
    let outcome = response
        .extensions()
        .get::<ProblemLabel>()
        .map(|label| label.0)
        .unwrap_or_else(|| label_for_status(status));
    coordinate
        .log_event(NewEvent {
            kind: EventKind::Request,
            name,
            outcome,
            status: Some(status),
            duration_ms: milliseconds_since(started),
            who_asked: attribution.who_asked(),
        })
        .await;
    response
}

pub fn milliseconds_since(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}
