CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    account_id UUID REFERENCES accounts (id) NOT NULL,
    family_id UUID DEFAULT uuidv7(),
    issued_at TIMESTAMPTZ DEFAULT NOW(),
    lasts_until TIMESTAMPTZ NOT NULL CHECK(issued_at < max_life),
    refresh_token_hash TEXT NOT NULL,
    refreshed_at TIMESTAMPTZ,
    is_revoked BOOL DEFAULT FALSE,
);
