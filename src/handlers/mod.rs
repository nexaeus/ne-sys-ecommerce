use axum::{Json, http::StatusCode, response::IntoResponse};

pub mod category;
pub mod health;
pub mod auth;
pub mod product;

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
