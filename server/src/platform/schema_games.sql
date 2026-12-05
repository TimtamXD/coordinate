CREATE TABLE IF NOT EXISTS team_goals (
    household_id TEXT PRIMARY KEY,
    treat TEXT NOT NULL CHECK (length(treat) BETWEEN 1 AND 40),
    goal_minutes INTEGER NOT NULL CHECK (goal_minutes BETWEEN 15 AND 1200)
);

CREATE TABLE IF NOT EXISTS team_goal_weeks (
    household_id TEXT NOT NULL,
    week_starts TEXT NOT NULL,
    goal_minutes INTEGER NOT NULL,
    earned_at TEXT,
    PRIMARY KEY (household_id, week_starts)
);

CREATE TABLE IF NOT EXISTS stickers_earned (
    household_id TEXT NOT NULL,
    sticker TEXT NOT NULL,
    earned_at TEXT NOT NULL,
    PRIMARY KEY (household_id, sticker)
);

CREATE TABLE IF NOT EXISTS game_settings (
    member_id TEXT PRIMARY KEY REFERENCES members(id) ON DELETE CASCADE,
    games_shown INTEGER NOT NULL
);
