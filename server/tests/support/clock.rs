use super::*;

pub fn moment(text: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").expect("test time")
}

#[derive(Clone)]
pub struct MovableClock {
    moment: std::sync::Arc<std::sync::Mutex<NaiveDateTime>>,
}

impl MovableClock {
    pub fn at(text: &str) -> MovableClock {
        MovableClock {
            moment: std::sync::Arc::new(std::sync::Mutex::new(moment(text))),
        }
    }

    pub fn move_on(&self, duration: chrono::Duration) {
        let mut moment = self.moment.lock().expect("clock");
        *moment += duration;
    }
}

impl coordinate::platform::clock::Clock for MovableClock {
    fn now(&self) -> NaiveDateTime {
        *self.moment.lock().expect("clock")
    }
}

pub async fn app_with_clock(clock: &MovableClock) -> Router {
    let database = Database::in_memory().await.expect("in-memory database");
    build_app(database, clock.clone()).await
}
