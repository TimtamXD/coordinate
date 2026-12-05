CREATE TABLE IF NOT EXISTS member_avatars (
    member_id TEXT PRIMARY KEY,
    avatar TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS agent_avatars (
    member_id TEXT NOT NULL,
    agent_name TEXT NOT NULL,
    avatar TEXT NOT NULL,
    PRIMARY KEY (member_id, agent_name)
);
