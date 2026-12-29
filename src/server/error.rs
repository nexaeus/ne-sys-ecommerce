use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use sqlx::migrate::MigrateError;
use std::env;

#[derive(Debug)]
// App Error
pub enum AppError {
    NotFound(String),
    Conflict(String),
    BadRequest(String),
    Database(sqlx::Error),
    Env(env::VarError),
    Migration(MigrateError),
    Io(std::io::Error),
    ArgonError(argon2::Error),
    ArgonPhcError(argon2::password_hash::phc::Error),
    ArgonHashError(argon2::password_hash::Error),
    JWTError(jsonwebtoken::errors::Error),
    JoinError(tokio::task::JoinError),
    SerdeJsonError(serde_json::Error),
    AxumHttpError(axum::http::Error),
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

impl From<env::VarError> for AppError {
    fn from(err: env::VarError) -> Self {
        Self::Env(err)
    }
}

impl From<MigrateError> for AppError {
    fn from(err: MigrateError) -> Self {
        Self::Migration(err)
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<argon2::Error> for AppError {
    fn from(err: argon2::Error) -> Self {
        Self::ArgonError(err)
    }
}

impl From<argon2::password_hash::phc::Error> for AppError {
    fn from(err: argon2::password_hash::phc::Error) -> Self {
        Self::ArgonPhcError(err)
    }
}

impl From<argon2::password_hash::Error> for AppError {
    fn from(err: argon2::password_hash::Error) -> Self {
        Self::ArgonHashError(err)
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        Self::JWTError(err)
    }
}

impl From<tokio::task::JoinError> for AppError {
    fn from(err: tokio::task::JoinError) -> Self {
        Self::JoinError(err)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        Self::SerdeJsonError(err)
    }
}

impl From<axum::http::Error> for AppError {
    fn from(err: axum::http::Error) -> Self {
        Self::AxumHttpError(err)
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
            AppError::Env(err) => {
                // Log the real ENV error for debugging
                eprintln!("Env Error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal server error occurred".into(),
                )
            }
            AppError::Migration(err) => {
                // Log the real Migration error for debugging
                eprintln!("Database Migration Error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal server error occurred".into(),
                )
            }
            AppError::Io(err) => {
                // Log the real IO error for debugging
                eprintln!("IO Error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal server error occurred".into(),
                )
            }
            AppError::ArgonError(err) => {
                // Log the real ArgonError error for debugging
                eprintln!("PasswordError Error: {:?}", err);
                (
                    StatusCode::UNAUTHORIZED,
                    "An internal server error occurred".into(),
                )
            }
            AppError::ArgonPhcError(err) => {
                // Log the real ArgonPhcError error for debugging
                eprintln!("PasswordError Error: {:?}", err);
                (
                    StatusCode::UNAUTHORIZED,
                    "An internal server error occurred".into(),
                )
            }
            AppError::ArgonHashError(err) => {
                // Log the real ArgonHashError error for debugging
                eprintln!("ArgonHashError Error: {:?}", err);
                (
                    StatusCode::UNAUTHORIZED,
                    "An internal server error occurred".into(),
                )
            }
            AppError::JWTError(err) => {
                // Log the real JWTError error for debugging
                eprintln!("JWT Error: {:?}", err);
                (
                    StatusCode::UNAUTHORIZED,
                    "An internal server error occurred".into(),
                )
            }
            AppError::JoinError(err) => {
                // Log the real JoinError error for debugging
                eprintln!("Join Error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal server error occurred".into(),
                )
            }
            AppError::SerdeJsonError(err) => {
                // Log the real SerdeJsonError error for debugging
                eprintln!("SerdeJson Error: {:?}", err);
                (
                    StatusCode::UNAUTHORIZED,
                    "An internal server error occurred".into(),
                )
            }
            AppError::AxumHttpError(err) => {
                // Log the real Axum Http error for debugging
                eprintln!("Axum Http Error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal server error occurred".into(),
                )
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}
