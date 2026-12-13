use crate::server::AppState;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde_json::json;
use std::time::Duration;
use tokio::time::timeout;

/// Check if system is alive.
#[axum_macros::debug_handler]
pub async fn liveness() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({
            "status": "alive",
        })),
    )
}

/// Check System's servicing readiness.
#[axum_macros::debug_handler]
pub async fn readiness(State(state): State<AppState>) -> impl IntoResponse {
    let db_check = timeout(
        Duration::from_secs(2),
        sqlx::query("SELECT 1").execute(state.db()),
    )
    .await;

    match db_check {
        Ok(Ok(_)) => (
            StatusCode::OK,
            Json(json!({
                "database": {
                    "status": "ready",
                    "database": "connected",
                }
            })),
        ),
        Ok(Err(err)) => {
            eprintln!("Database Readiness query failed: {err}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "unhealthy",
                    "database": "disconnected",
                })),
            )
        }
        Err(_) => {
            eprintln!("Database Readiness query timed out!");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "unhealthy",
                    "database": "timeout",
                })),
            )
        }
    }
}
