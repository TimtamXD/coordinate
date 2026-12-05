CREATE TABLE IF NOT EXISTS agent_nicknames (
    member_id TEXT NOT NULL REFERENCES members(id),
    agent_name TEXT NOT NULL,
    nickname TEXT NOT NULL,
    PRIMARY KEY (member_id, agent_name)
);
