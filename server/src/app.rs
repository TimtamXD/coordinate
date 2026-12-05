use axum::Router;
use axum::middleware::{from_fn, from_fn_with_state};

use crate::coordinate::Coordinate;
use crate::http::reminders_on_each_visit::send_due_reminders_after_each_visit;
use crate::http::request_log::log_each_request;
use crate::http::same_site::only_the_dashboard_changes_things;
use crate::http::{
    account_routes, activity_routes, agent_routes, avatar_routes, backup_routes, billing_routes,
    calendar_routes, chores_routes, event_log_routes, feedback_routes, games_routes,
    hosting_routes, household_routes, inventory_routes, members_routes, notification_routes,
    oauth_routes, today_routes, web_assets,
};
use crate::mcp;
use crate::platform::clock::Clock;
use crate::platform::database::Database;

pub async fn build_app(database: Database, clock: impl Clock + 'static) -> Router {
    let coordinate = Coordinate::start(database, clock)
        .await
        .expect("Coordinate starts");
    router_for(coordinate)
}

pub async fn build_app_with_push(
    database: Database,
    clock: impl Clock + 'static,
    transport: std::sync::Arc<dyn crate::notifications::push::PushTransport>,
) -> Router {
    let coordinate = Coordinate::start(database, clock)
        .await
        .expect("Coordinate starts")
        .with_push_transport(transport);
    router_for(coordinate)
}

pub fn router_for(coordinate: Coordinate) -> Router {
    Router::new()
        .merge(account_routes::routes())
        .merge(household_routes::routes())
        .merge(members_routes::routes())
        .merge(avatar_routes::routes())
        .merge(games_routes::routes())
        .merge(billing_routes::routes())
        .merge(chores_routes::routes())
        .merge(inventory_routes::routes())
        .merge(activity_routes::routes())
        .merge(agent_routes::routes())
        .merge(calendar_routes::routes())
        .merge(feedback_routes::routes())
        .merge(event_log_routes::routes())
        .merge(backup_routes::routes())
        .merge(notification_routes::routes())
        .merge(oauth_routes::routes())
        .merge(hosting_routes::routes())
        .merge(today_routes::routes())
        .merge(mcp::http_route::routes())
        .fallback(web_assets::serve_dashboard)
        .layer(from_fn(only_the_dashboard_changes_things))
        .layer(from_fn_with_state(coordinate.clone(), log_each_request))
        .layer(from_fn_with_state(
            coordinate.clone(),
            send_due_reminders_after_each_visit,
        ))
        .with_state(coordinate)
}
