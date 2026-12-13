use crate::{
    functions::{auth::authenticate_user, hash_password},
    models::user::{User, UserLogin, UserRegistration, UserRoles},
    server::{AppState, error::AppError},
};
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde_json::json;

#[axum_macros::debug_handler]
/// User login
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<UserLogin>,
) -> Result<impl IntoResponse, AppError> {
    let user_data: User = sqlx::query_as("SELECT * FROM users WHERE email=$1")
        .bind(&payload.email)
        .fetch_one(state.db())
        .await?;

    let auth = authenticate_user(payload, user_data.password_hash);

    match auth {
        Ok(result) => Ok((StatusCode::OK, Json(json!({"result":result})))),
        Err(err) => Err(err),
    }
}

#[axum_macros::debug_handler]
/// User Registration
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<UserRegistration>,
) -> Result<impl IntoResponse, AppError> {
    let query_text =
        "INSERT INTO users (email, password_hash, role) VALUES ($1, $2, $3) RETURNING *";
    let password_hash = hash_password(&payload.password)?;

    let query_result: User = sqlx::query_as(sqlx::AssertSqlSafe(query_text))
        .bind(&payload.email)
        .bind(&password_hash)
        .bind(UserRoles::CUSTOMER)
        .fetch_one(state.db())
        .await?;

    Ok((StatusCode::CREATED, Json(query_result))) // Just testing to see results, i will remove this soon.
}
