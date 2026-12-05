CREATE TABLE IF NOT EXISTS household_backups (
    household_id TEXT PRIMARY KEY,
    downloaded_at TEXT NOT NULL,
    downloaded_by_member_id TEXT NOT NULL
);
