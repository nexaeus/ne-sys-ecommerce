use crate::{
    models::{
        account::{AccountAuth, AccountLogin},
    },
    security::{
        auth::{email_exists, is_valid_email, try_login, LoginResult},
        session::terminate_session_by_account_id,
    },
    server::{AppState, error::AppError},
    middleware::auth::CurrentUser,
};
use axum::{Extension, Json, extract::State, http::{header, StatusCode}, response::{IntoResponse, Response}};
use serde_json::json;
use std::env;

#[axum_macros::debug_handler]
/// Session Refresh
pub async fn _refresh(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    Ok(())
}

/// Client side generic response for authentication failure
pub fn auth_failure_response() -> (StatusCode, axum::Json<serde_json::Value>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({
            "status":"failure",
            "message":"Invalid email or password!"
        })),
    )
}

#[axum_macros::debug_handler]
/// Account Login
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AccountLogin>,
) -> Result<impl IntoResponse, AppError> {
    // Check if email is valid gmail string
    if !is_valid_email(&payload.email) { return Ok(auth_failure_response()) };

    // Even if Account email not registered,
    // run a false hash verification to prevent timing attacks
    match email_exists(&payload.email, state.db()).await? {
        Some(data) => {
            let result: LoginResult = try_login(
                true,
                Some(state.db()),
                payload,
                data, /*Sort this out*/
            )
            .await?;

            if result.success {
                // Password matched, token issued
                Ok((
                    StatusCode::OK,
                    Json(serde_json::to_value(&result)?),
                ))
            }
            else { Ok(auth_failure_response()) }
        },
        None => {
            let _ = try_login(
                false,
                None,
                payload,
                AccountAuth {
                    id: None,
                    email: env::var("DUMMY_ACCOUNT_EMAIL")?,
                    password_hash: env::var("DUMMY_PASSWORD_HASH")?,
                },
            ).await?;

            Ok(auth_failure_response())
        },
    }
}

#[axum_macros::debug_handler]
/// Account Logout
pub async fn logout(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>
) -> Result<impl IntoResponse, AppError> {
    let _result = terminate_session_by_account_id(&current_user.id, state.db()).await?;

    let response = (StatusCode::OK, Json(json!({
        "status":"success",
        "message":"logout was successful."f
    })));

    Ok(response)
}
