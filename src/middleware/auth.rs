use axum::{extract::Request, middleware::Next};

use crate::{
    models::account::AccountRoles, security::jwt::token_verification, server::error::AppError,
};

pub struct VerifiedToken {
    issued_at: usize,
    expires_at: usize,
    role: AccountRoles,
    token_type: String,
}

pub fn access_authorization(request: Request, next: Next) -> Result<VerifiedToken, AppError> {
    match request.headers().get("Authorization") {
        Some(value) => {
            let value = value.to_str()?.
        },
        None => {
            return Err(AppError::BadRequest(
                "No authorization token supplied!!!".to_string(),
            ));
        }
    }

    match token_verification(token) {
        Ok(value) => Ok(VerifiedToken {
            issued_at: value.0.iat,
            expires_at: value.0.exp,
            role: AccountRoles::from(
                value
                    .1
                    .extras
                    .inner()
                    .get("role")
                    .unwrap()
                    .to_string()
                    .as_str(),
            ),
            token_type: value.1.extras.inner().get("ttype").unwrap().to_string(),
        }),
        Err(err) => Err(err),
    }
}
