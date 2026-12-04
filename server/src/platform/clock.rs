use chrono::{Local, NaiveDateTime, Timelike};

pub trait Clock: Send + Sync {
    fn now(&self) -> NaiveDateTime;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> NaiveDateTime {
        Local::now()
            .naive_local()
            .with_nanosecond(0)
            .unwrap_or_default()
    }
}

pub struct FixedClock {
    moment: NaiveDateTime,
}

impl FixedClock {
    pub fn at(moment: NaiveDateTime) -> FixedClock {
        FixedClock { moment }
    }
}

impl Clock for FixedClock {
    fn now(&self) -> NaiveDateTime {
        self.moment
    }
}
