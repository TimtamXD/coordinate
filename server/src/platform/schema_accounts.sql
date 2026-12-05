CREATE TABLE IF NOT EXISTS settings (
    name TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE accounts (
    id TEXT PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    recovery_hash TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    last_seen_at TEXT NOT NULL
);

CREATE TABLE households (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    join_code_hash TEXT UNIQUE,
    join_code_expires_at TEXT,
    is_from_before_accounts INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE TABLE attempts (
    purpose TEXT NOT NULL,
    subject TEXT NOT NULL,
    attempted_at TEXT NOT NULL
);

CREATE INDEX attempts_by_subject ON attempts (purpose, subject, attempted_at);

CREATE TABLE members_with_accounts (
    id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL REFERENCES households(id),
    account_id TEXT REFERENCES accounts(id),
    name TEXT NOT NULL,
    colour TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('owner', 'member')),
    key_hash TEXT UNIQUE,
    agent_name TEXT,
    calendar_version INTEGER NOT NULL DEFAULT 1,
    joined_at TEXT NOT NULL,
    left_at TEXT
);

CREATE INDEX members_by_account ON members_with_accounts (account_id);
CREATE INDEX members_by_household ON members_with_accounts (household_id);

ALTER TABLE chores ADD COLUMN household_id TEXT;
ALTER TABLE items ADD COLUMN household_id TEXT;
ALTER TABLE shopping ADD COLUMN household_id TEXT;
ALTER TABLE notes ADD COLUMN household_id TEXT;
ALTER TABLE activity ADD COLUMN household_id TEXT;

CREATE INDEX chores_by_household ON chores (household_id);
CREATE INDEX items_by_household ON items (household_id);
CREATE INDEX shopping_by_household ON shopping (household_id);
CREATE INDEX notes_by_household ON notes (household_id);
CREATE INDEX activity_by_household ON activity (household_id);
