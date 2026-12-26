use uuid::Uuid;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[allow(dead_code)]
#[derive(Serialize, sqlx::FromRow)]
pub struct Session {
    id: Uuid,
    pub account_id: Uuid,
    pub family_id: Uuid,
    token_hash: String,
    created_at: OffsetDateTime,
    lasts_until: OffsetDateTime,
    rolled_over_at: OffsetDateTime,
    is_terminated: bool,
}

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct NewSession {
    pub account_id: Uuid,
    pub token_hash: String,
    pub lasts_until: OffsetDateTime,
}

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct RolledOverSession {
    pub account_id: Uuid,
    pub token_hash: String,
    pub lasts_until: OffsetDateTime,
    pub rolled_over_at: OffsetDateTime,
}
