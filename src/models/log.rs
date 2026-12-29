use time::OffsetDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[sqlx(type_name = "log_trigger")]
pub enum LogTrigger {
    #[sqlx(rename = "ACCOUNT_CREATION")]
    ACCOUNT_CREATION,
    #[sqlx(rename = "FAILED_LOGIN")]
    FAILED_LOGIN,
}

// Log Model
#[allow(dead_code)]
#[derive(Serialize, sqlx::FromRow)]
pub struct Log {
    pub id: Uuid,
    pub created_at: OffsetDateTime,
    pub event_type: LogTrigger,
    pub log_data: String,
}

// New Log Creation Model
#[allow(dead_code)]
#[derive(Deserialize)]
pub struct CreateLog {
    pub event_type: LogTrigger,
    pub log_data: String,
}
