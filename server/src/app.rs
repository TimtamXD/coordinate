use axum::Router;

use crate::household::Household;
use crate::http::{
    activity_routes, calendar_routes, chores_routes, inventory_routes, members_routes, web_assets,
};
use crate::mcp;
use crate::platform::clock::Clock;
use crate::platform::database::Database;

pub fn build_app(database: Database, clock: impl Clock + 'static) -> Router {
    let household = Household::new(database, clock);
    Router::new()
        .merge(members_routes::routes())
        .merge(chores_routes::routes())
        .merge(inventory_routes::routes())
        .merge(activity_routes::routes())
        .merge(calendar_routes::routes())
        .merge(mcp::http_route::routes())
        .fallback(web_assets::serve_dashboard)
        .with_state(household)
}
