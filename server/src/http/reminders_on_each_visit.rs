use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::coordinate::Coordinate;

pub async fn send_due_reminders_after_each_visit(
    State(coordinate): State<Coordinate>,
    request: Request,
    next: Next,
) -> Response {
    let response = next.run(request).await;
    coordinate.send_due_reminders_or_say_why().await;
    response
}
