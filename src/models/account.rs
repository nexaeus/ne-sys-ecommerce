use time::OffsetDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[sqlx(type_name = "account_role")]
pub enum AccountRoles {
    #[sqlx(rename = "CUSTOMER")]
    CUSTOMER,
    #[sqlx(rename = "ADMIN")]
    ADMIN,
}

// Account Model
#[allow(dead_code)]
#[derive(Serialize, sqlx::FromRow)]
pub struct Account {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub role: AccountRoles,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AccountAuth {
    pub id: Option<Uuid>,
    pub email: String,
    pub password_hash: String,
}

// New Account Creation Model
#[allow(dead_code)]
#[derive(Deserialize)]
pub struct CreateAccount {
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
}

// Account Registration
#[allow(dead_code)]
#[derive(Deserialize)]
pub struct RegisterAccount {
    pub username: String,
    pub email: String,
    pub password: String,
}

// Account Login Model
#[derive(Deserialize)]
pub struct AccountLogin {
    pub email: String,
    pub password: String,
}
