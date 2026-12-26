/* In this module lays all route handlers */
use crate::server::error::AppError;
use axum::{Json, http::StatusCode, response::IntoResponse};
use sqlx::PgPool;

pub mod account;
pub mod auth;
pub mod health;

/// Placeholder for unimplemented functionality
pub async fn not_implemented() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}

/// FALLBACK
pub async fn fallback_handler() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({"error":"Resource not found"})),
    )
}

/// Check if email address has already been used by a registered account
pub async fn email_exists(conn: &PgPool, supplied_email: &String) -> Result<bool, AppError> {
    match sqlx::query("SELECT * FROM Accounts WHERE email=$1")
        .bind(supplied_email)
        .fetch_optional(conn)
        .await?
    {
        Some(_) => Ok(true),
        None => Ok(false),
    }
}
