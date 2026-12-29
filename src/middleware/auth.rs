use axum::{
    Extension,
    extract::{Request, State},
    http::{
        header::{self, HeaderValue},
        StatusCode,
    },
    middleware::{self, Next},
    response::{
        IntoResponse,
        Response,
    },
};

use crate::{
    models::account::AccountRoles,
    security::jwt::{
        token_verification,
    },
    server::{
        AppState,
        error::AppError,
    },
};

use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct CurrentUser {
    pub id: Uuid,
    pub role: AccountRoles,
}

/// Access Authorization middleware
pub async fn authorization(
    State(state): State<AppState>,
    mut request: Request,
    next: Next
) -> Result<Response, AppError> {
    let auth_header = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)
        .map_err(|e| AppError::BadRequest(e.to_string()))?; // Create Proper Error Representations

    let token = auth_header
        .strip_prefix("Bearer ")
        .or_else(|| auth_header.strip_prefix("bearer "))
        .map(str::trim)
        .ok_or(StatusCode::UNAUTHORIZED)
        .map_err(|e| AppError::BadRequest(e.to_string()))?; // Create Proper Error Representations

    let claims = token_verification(token)?;
    let id = claims.sub; // Create Proper Error Representations

    let role: AccountRoles = sqlx::query_scalar("SELECT role FROM accounts WHERE id=$1")
        .bind(&id)
        .fetch_one(state.db())
        .await?;

    let authd_user = CurrentUser {
        id,
        role,
    };

    request.extensions_mut().insert(authd_user);
    let response = next.run(request).await;
    Ok(response)
}
