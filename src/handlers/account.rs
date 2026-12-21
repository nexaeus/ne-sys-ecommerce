use crate::{
    handlers::email_exists,
    models::account::AccountLoginOrReg,
    security::hash_password,
    server::{AppState, error::AppError},
};
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde_json::json;

#[axum_macros::debug_handler]
/// Account Registration
pub async fn register_account(
    State(state): State<AppState>,
    Json(payload): Json<AccountLoginOrReg>,
) -> Result<impl IntoResponse, AppError> {
    let AccountLoginOrReg { email, password } = payload;
    // Check if email exists
    let email_check = email_exists(state.db(), &email).await?;

    if !email_check {
        // Query pre-made text
        let query_text = "INSERT INTO accounts (email, password_hash, role) VALUES ($1, $2)";

        let password_hash = tokio::task::spawn_blocking(move || match hash_password(&password) {
            Ok(result) => Ok(result),
            Err(err) => Err(err),
        })
        .await??;

        let _ = sqlx::query(sqlx::AssertSqlSafe(query_text))
            .bind(&email)
            .bind(&password_hash)
            .execute(state.db())
            .await?;

        Ok((
            StatusCode::CREATED,
            Json(json!({
                "status":"success",
                "message":format!("Account with email: '{}' created!", email)
            })),
        ))
    } else {
        Ok((
            StatusCode::CONFLICT,
            Json(json!({
                "status":"failure",
                "message":"An account with the same email already exists"
            })),
        ))
    }
}

/// Activate a currently deactivated account
pub async fn _activate_account() {}

/// Deactivate an account,
/// will be permanently deleted based on policy specified duration
pub async fn _deactivate_account() {}
