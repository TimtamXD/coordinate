
CREATE TABLE IF NOT EXISTS home (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    name TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS members (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    colour TEXT NOT NULL,
    key TEXT NOT NULL UNIQUE,
    calendar_token TEXT NOT NULL UNIQUE,
    joined_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS chores (
    id TEXT PRIMARY KEY,
    body TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS items (
    id TEXT PRIMARY KEY,
    body TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS shopping (
    id TEXT PRIMARY KEY,
    body TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS notes (
    id TEXT PRIMARY KEY,
    member_id TEXT NOT NULL REFERENCES members(id),
    agent TEXT NOT NULL,
    transcript TEXT NOT NULL,
    summary TEXT NOT NULL,
    posted_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS feedback (
    id TEXT PRIMARY KEY,
    member_id TEXT NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('idea', 'broken', 'praise')),
    message TEXT NOT NULL CHECK (length(message) BETWEEN 1 AND 2000),
    sent_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS activity (
    id TEXT PRIMARY KEY,
    member_id TEXT NOT NULL REFERENCES members(id),
    agent TEXT,
    summary TEXT NOT NULL,
    record_kind TEXT NOT NULL,
    record_id TEXT NOT NULL,
    before_body TEXT,
    happened_at TEXT NOT NULL,
    undone_at TEXT
);

CREATE TABLE IF NOT EXISTS agent_names (
    key TEXT PRIMARY KEY,
    agent TEXT NOT NULL
);
