use uuid::Uuid;
use serde::{Deserialize, Serialize}
use chrono::{DateTime, Utc};

#[allow(dead_code)]
#[derive(Serialize, sqlx::FromRow)]
pub struct Session {
    id Uuid,
    account_id Uuid,
    family_id Uuid,
    token_hash String,
    created_at DateTime<Utc>,
    lasts_until DateTime<Utc>,
    rolled_over_at DateTime<Utc>,
    is_terminated bool,
}

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct NewSession {
    account_id Uuid,
    token_hash String,
    lasts_until DateTime<Utc>,
}

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct RoollOverSession {
    account_id Uuid,
    family_id Uuid,
    token_hash String,
    lasts_until DateTime<Utc>,
}
