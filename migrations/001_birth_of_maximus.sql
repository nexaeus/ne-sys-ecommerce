-- ACCOUNT ROLES
CREATE TYPE account_role AS ENUM ('CUSTOMER', 'ADMIN');

--LOG TRIGGER
CREATE TYPE log_trigger AS ENUM ('ACCOUNT_CREATION', 'FAILED_LOGIN');

-- ACCOUNTS TABLE
CREATE TABLE accounts (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    username CHARACTER VARYING(12) NOT NULL UNIQUE,
    email CHARACTER VARYING(255) NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role account_role DEFAULT 'CUSTOMER',
    created_at TIMESTAMPTZ DEFAULT now(),
    is_active BOOLEAN DEFAULT TRUE
);

-- CUSTOMER DETAILS TABLE
CREATE TABLE customer_details (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    account_id uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    role account_role DEFAULT 'CUSTOMER',
    first_name TEXT NOT NULL,
    last_name TEXT NOT NULL,
    phone TEXT NOT NULL UNIQUE,
    address TEXT NOT NULL,
    birth_date TIMESTAMPTZ NOT NULL CHECK (birth_date < now()),
    UNIQUE (account_id, role)
);

-- SESSIONS TABLE
CREATE TABLE sessions (
    id uuid PRIMARY KEY DEFAULT uuidV7(),
    account_id uuid NOT NULL REFERENCES accounts (id),
    family_id uuid DEFAULT uuidV7(),
    token_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT now(),
    lasts_until TIMESTAMPTZ NOT NULL,
    rolled_over_at TIMESTAMPTZ,
    is_terminated BOOLEAN DEFAULT FALSE
);

--Ensure an account has only one active session at a time
CREATE UNIQUE INDEX uq_active_token_per_account
ON sessions (account_id)
WHERE is_terminated = FALSE;

--LOGS TABLE
CREATE TABLE logs (
    id uuid PRIMARY KEY DEFAULT uuidV7(),
    created_at TIMESTAMPTZ DEFAULT now(),
    event_type log_trigger,
    log_data TEXT NOT NULL
);
