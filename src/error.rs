use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use sqlx::migrate::MigrateError;
use std::env;

// Startup Error
#[derive(Debug)]
pub enum StartupError {
    Env(env::VarError),
    Database(sqlx::Error),
    Migration(MigrateError),
    Io(std::io::Error),
}

impl From<env::VarError> for StartupError {
    fn from(err: env::VarError) -> Self {
        Self::Env(err)
    }
}

impl From<sqlx::Error> for StartupError {
    fn from(err: sqlx::Error) -> Self {
        Self::Database(err)
    }
}

impl From<MigrateError> for StartupError {
    fn from(err: MigrateError) -> Self {
        Self::Migration(err)
    }
}

impl From<std::io::Error> for StartupError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

// App Error
pub enum AppError {
    NotFound(String),
    Conflict(String),
    BadRequest(String),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            // Handle `fetch_one` returning 0 rows
            sqlx::Error::RowNotFound => AppError::NotFound("Resource not found".into()),

            // Inspect specific PostgreSQL error codes
            sqlx::Error::Database(db_err) => match db_err.code().as_deref() {
                Some("23505") => {
                    AppError::Conflict("A record with this unique value already exists".into())
                }
                Some("23503") => {
                    AppError::BadRequest("Referenced foreign key record does not exist".into())
                }
                Some("22P02") => AppError::BadRequest("Invalid input syntax".into()),
                _ => AppError::Database(err),
            },
            _ => AppError::Database(err),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Database(err) => {
                // Log the real internal DB error for debugging
                eprintln!("Internal Database Error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal server error occurred".into(),
                )
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}
