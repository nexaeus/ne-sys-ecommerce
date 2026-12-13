use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[sqlx(type_name = "user_role")]
pub enum UserRoles {
    #[sqlx(rename = "CUSTOMER")]
    CUSTOMER,
    #[sqlx(rename = "ADMIN")]
    ADMIN,
}

// User Model
#[derive(Serialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub role: UserRoles,
    pub created_at: DateTime<Utc>,
}

// New User Creation Model
#[derive(Deserialize)]
pub struct CreateUser {
    pub email: String,
    pub password_hash: String,
    pub role: String,
}

// New User Creation Model
#[derive(Deserialize)]
pub struct UserRegistration {
    pub email: String,
    pub password: String,
}

// User Login Model
#[derive(Deserialize)]
pub struct UserLogin {
    pub email: String,
    pub password: String,
}
