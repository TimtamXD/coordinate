use chrono::{Duration, NaiveDateTime};
use serde_json::json;

use super::labels::WORKED;
use super::model::{EventKind, LoggedEvent, NewEvent, WhoAsked};
use super::output::print_log_line;
use super::store::{clear_events_before, recent_events, record_event};
use crate::coordinate::Coordinate;
use crate::household::Household;
use crate::households::management::require_owner;
use crate::households::model::Hosting;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

const DAYS_KEPT: i64 = 30;
const TIDY_EVERY_MINUTES: i64 = 60;

pub fn log_line(event: &NewEvent) -> String {
    json!({ "coordinate_event": event }).to_string()
}

fn oldest_kept(now: NaiveDateTime) -> NaiveDateTime {
    now - Duration::days(DAYS_KEPT)
}

impl Coordinate {
    pub async fn log_event(&self, event: NewEvent) {
        print_log_line(&log_line(&event));
        if let Err(problem) = self.store_event(&event).await {
            eprintln!("event log problem: {problem}");
        }
    }

    pub async fn log_startup(&self) {
        let hosting = match self.hosting() {
            Hosting::Home => "home",
            Hosting::Cloud => "cloud",
        };
        self.log_event(NewEvent {
            kind: EventKind::Startup,
            name: format!("{hosting} v{}", env!("CARGO_PKG_VERSION")),
            outcome: WORKED,
            status: None,
            duration_ms: 0,
            who_asked: WhoAsked::default(),
        })
        .await;
    }

    async fn store_event(&self, event: &NewEvent) -> HouseholdResult<()> {
        let now = self.clock.now();
        let connection = self.database.lock().await;
        if self.is_time_to_tidy_the_event_log(now) {
            clear_events_before(&connection, oldest_kept(now)).await?;
        }
        record_event(&connection, event, now).await
    }

    fn is_time_to_tidy_the_event_log(&self, now: NaiveDateTime) -> bool {
        let mut last_tidied = self
            .event_log_tidied
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let is_due =
            last_tidied.is_none_or(|tidied| now - tidied >= Duration::minutes(TIDY_EVERY_MINUTES));
        if is_due {
            *last_tidied = Some(now);
        }
        is_due
    }
}

impl Household {
    pub async fn event_log(&self, actor: &Actor) -> HouseholdResult<Vec<LoggedEvent>> {
        require_owner(actor)?;
        let since = oldest_kept(self.clock.now());
        recent_events(&*self.database.lock().await, &self.id, since).await
    }
}
