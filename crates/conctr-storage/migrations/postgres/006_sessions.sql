CREATE TABLE conctr_sessions (
    id text PRIMARY KEY,
    account_id text NOT NULL REFERENCES conctr_accounts(id) ON DELETE CASCADE,
    expires_at bigint NOT NULL
);
CREATE INDEX conctr_sessions_account ON conctr_sessions(account_id);
