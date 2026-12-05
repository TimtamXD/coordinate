CREATE TABLE IF NOT EXISTS oauth_apps (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    return_addresses TEXT NOT NULL,
    registered_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS oauth_sign_in_codes (
    code_hash TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    member_id TEXT NOT NULL,
    return_address TEXT NOT NULL,
    challenge TEXT NOT NULL,
    expires_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS oauth_connections (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    member_id TEXT NOT NULL,
    access_hash TEXT NOT NULL UNIQUE,
    access_expires_at TEXT NOT NULL,
    refresh_hash TEXT NOT NULL UNIQUE,
    refresh_expires_at TEXT NOT NULL,
    connected_at TEXT NOT NULL,
    last_used_at TEXT
);

CREATE TABLE IF NOT EXISTS oauth_used_refresh_tokens (
    refresh_hash TEXT PRIMARY KEY,
    connection_id TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS oauth_connections_by_member ON oauth_connections (member_id);
