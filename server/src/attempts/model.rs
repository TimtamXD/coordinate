use chrono::Duration;

#[derive(Debug, Clone, Copy)]
pub struct AttemptLimit {
    pub purpose: &'static str,
    pub most: i64,
    pub within: Duration,
}

pub struct Subject<'subject> {
    pub limit: AttemptLimit,
    pub who: &'subject str,
}
