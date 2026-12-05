CREATE TABLE IF NOT EXISTS household_invites (
    household_id TEXT PRIMARY KEY REFERENCES households(id),
    nonce TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    made_by_member_id TEXT NOT NULL,
    expires_at TEXT NOT NULL
);
