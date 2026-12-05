CREATE TABLE IF NOT EXISTS event_log (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    name TEXT NOT NULL,
    outcome TEXT NOT NULL,
    status INTEGER,
    duration_ms INTEGER NOT NULL,
    household_id TEXT,
    member_id TEXT,
    agent TEXT,
    happened_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS event_log_by_household ON event_log (household_id, happened_at);
CREATE INDEX IF NOT EXISTS event_log_by_time ON event_log (happened_at);
