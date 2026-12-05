CREATE TABLE IF NOT EXISTS push_devices (
    id TEXT PRIMARY KEY,
    member_id TEXT NOT NULL,
    endpoint TEXT NOT NULL UNIQUE,
    p256dh TEXT NOT NULL,
    auth TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS push_devices_by_member ON push_devices (member_id);

CREATE TABLE IF NOT EXISTS notification_settings (
    member_id TEXT PRIMARY KEY,
    pings INTEGER NOT NULL,
    reminders INTEGER NOT NULL,
    quiet_overnight INTEGER NOT NULL,
    minutes_before_chores INTEGER NOT NULL,
    time_zone TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS pings (
    id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL,
    from_member_id TEXT NOT NULL,
    to_member_id TEXT NOT NULL,
    message TEXT NOT NULL CHECK (length(message) BETWEEN 1 AND 140),
    sent_at TEXT NOT NULL,
    read_at TEXT
);
CREATE INDEX IF NOT EXISTS pings_to_member ON pings (to_member_id, sent_at);
CREATE INDEX IF NOT EXISTS pings_from_member ON pings (from_member_id, sent_at);

CREATE TABLE IF NOT EXISTS reminders (
    id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL,
    set_by_member_id TEXT NOT NULL,
    for_member_id TEXT NOT NULL,
    message TEXT NOT NULL CHECK (length(message) BETWEEN 1 AND 140),
    due_at TEXT NOT NULL,
    created_at TEXT NOT NULL,
    sent_at TEXT,
    cancelled_at TEXT
);
CREATE INDEX IF NOT EXISTS reminders_waiting ON reminders (sent_at, cancelled_at, due_at);

CREATE TABLE IF NOT EXISTS chore_reminders_sent (
    chore_id TEXT NOT NULL,
    starts_at TEXT NOT NULL,
    member_id TEXT NOT NULL,
    sent_at TEXT NOT NULL,
    PRIMARY KEY (chore_id, starts_at, member_id)
);

CREATE TABLE IF NOT EXISTS inbox_seen (
    member_id TEXT PRIMARY KEY,
    seen_at TEXT NOT NULL
);
