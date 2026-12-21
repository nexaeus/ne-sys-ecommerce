use crate::{
    models::{
        account::{AccountAuth, AccountLogin, AccountRoles},
        session::NewSession,
    },
    security::{
        auth::{authenticate_account, is_valid_email},
        jwt::{Claims, token_issuance},
    },
    server::{AppState, error::AppError},
};
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde_json::json;
use std::env;

#[axum_macros::debug_handler]
/// Session Refresh
pub async fn _refresh(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    Ok(())
}

#[axum_macros::debug_handler]
/// Account Login
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AccountLogin>,
) -> Result<impl IntoResponse, AppError> {
    let AccountLogin {email, password} = payload;

    if !is_valid_email(&email) return Ok((
        StatusCode::UNAUTHORIZED,
        Json(json!({"status":"failure", "message":"invalid email!"}))
    ));
    
    let data: Option<AccountAuth> =
        sqlx::query_as("SELECT id, email, password_hash FROM accounts WHERE email=$1")
            .bind(&payload.email)
            .fetch_optional(state.db())
            .await?;

    // Even if Account email not registered,
    // run a false hash verification to prevent timing attacks
    match data {
        Some(data) => Ok(login_helper(
            true,
            Some(state.db()),
            payload,
            data,
            Some(Claims {exp:,iat:,sub:,}), /*Sort this out*/
        )
        .await?),
        None => Ok(login_helper(
            false,
            None,
            payload,
            AccountAuth {
                email: env::var("DUMMY_ACCOUNT_EMAIL")?,
                password_hash: env::var("DUMMY_PASSWORD_HASH")?,
            },
            None,
        )
        .await?),
    }
}

/// Extra functionality for login handler
async fn login_helper(
    in_db: bool,
    pool: Option(&PgPool),
    payload: AccountLogin,
    data: AccountAuth,
    claims: Option<Claims>,
) -> Result<impl IntoResponse, AppError> {
    // Extract Account login data
    let AccountLogin { password, .. } = payload;
    let AccountAuth {
        id,
        password_hash,
        ..
    } = data;
    // Run Account auth
    let auth =
        tokio::task::spawn_blocking(move || authenticate_account(password, password_hash).is_ok())
            .await?;

    if in_db {
        if auth {
            let refresh_token_part = ""; // create function and make call
            let session_id = create_session(
                NewSession {
                    account_id: id,
                    token_hash: refresh_token_part,
                    lasts_until:, // sort this out
                },
                pool.unwrap()
            ).await?;

            // Issue JWT token
            let access_token = token_issuance(claims.unwrap())?;
            let refresh_token = format("{}.{}", session_id, refresh_token_part);
            // Password matched, token issued
            Ok((
                StatusCode::OK,
                Json(json!({
                    "status":"success",
                    "access_token": access_token,
                    "refresh_token": refresh_token
                })),
            ))
        } else {
            // Password did not match
            Ok((
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "status":"failure",
                    "message":"Invalid email or password!"
                })),
            ))
        }
    } else {
        // Email not even valid bro, but you ain't got to know that explicitly
        Ok((
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "status":"failure",
                "message":"Invalid email or password!"
            })),
        ))
    }
}

#[axum_macros::debug_handler]
/// Account Logout
pub async fn _logout() -> Result<impl IntoResponse, AppError> {
    Ok(())
}
