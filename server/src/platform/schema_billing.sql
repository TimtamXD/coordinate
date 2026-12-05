
CREATE TABLE IF NOT EXISTS household_plans (
    household_id TEXT PRIMARY KEY,
    trial_ends_at TEXT NOT NULL,
    had_trial INTEGER NOT NULL,
    customer_id TEXT,
    subscription_id TEXT,
    subscription_status TEXT,
    plan TEXT CHECK (plan IN ('monthly', 'yearly')),
    paid_until TEXT,
    cancels_at_period_end INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS billing_trials (
    account_id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL
);
