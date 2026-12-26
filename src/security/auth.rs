use crate::{
    security::{
        verify_password,
        refresh::create_token,
        session::create_session,
        jwt::{Claims, ClaimsSub, token_issuance},
    },
    server::error::AppError,
    models::{
        account::{AccountAuth, AccountLogin},
        session::NewSession
    },
};
use serde::{Serialize};
use jsonwebtoken::get_current_timestamp;
use sqlx::PgPool;
use time::OffsetDateTime;


/// Account Authentication Functionality
fn authenticate_account(
    account_password: String,
    password_hash: String,
) -> Result<(), AppError> {
    let verify = verify_password(account_password.as_str(), password_hash);

    // If password match successful then all okay else error
    match verify {
        Ok(()) => Ok(()),
        Err(err) => Err(err),
    }
}

pub async fn email_exists(email: &String, conn: &PgPool) ->
Result<Option<AccountAuth>, AppError> {
    let result: Option<AccountAuth> = sqlx::query_as("SELECT id, email, password_hash FROM accounts WHERE email=$1")
        .bind(email)
        .fetch_optional(conn)
        .await?;

    Ok(result)
}

pub fn is_valid_email(email: &String) -> bool {
    if email.len() > 255 {false}
    else if !email.ends_with("@gmail.com") {false}
    else {true}
}

pub fn is_valid_username(username: &String) -> bool {
    if username.len() > 16 {false}
    else {true}
}

fn create_utc_date(duration_in_hours: i64) -> OffsetDateTime {
    let timestamp = get_current_timestamp() as i64 + 3600 as i64 * duration_in_hours;

    OffsetDateTime::from_unix_timestamp(timestamp).unwrap()
}

/// Login Result
#[derive(Serialize)]
pub struct LoginResult {
    pub success: bool,
    access_token: String,
    refresh_token: String,
}

/// Extra functionality for login handler
pub async fn try_login(
    in_db: bool,
    pool: Option<&PgPool>,
    payload: AccountLogin,
    data: AccountAuth,
) -> Result<LoginResult, AppError> {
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

    let id = id.unwrap();

    if in_db {
        if auth {
            let refresh_token_part = create_token().to_string(); // create function and make call
            let session_id = create_session(
                NewSession {
                    account_id: id.clone(),
                    token_hash: refresh_token_part.clone(),
                    lasts_until: create_utc_date(1),
                },
                None,
                pool.unwrap()
            ).await?;

            // Issue JWT token
            let claims = Claims {
                exp: get_current_timestamp() as usize + 1800,
                iat: get_current_timestamp() as usize,
                sub: ClaimsSub { id },
            };
            let access_token = token_issuance(claims)?;
            let refresh_token = format!("{}.{}", session_id, refresh_token_part);

            // return result of login
            Ok(LoginResult {
                success: true,
                access_token: access_token,
                refresh_token: refresh_token,
            })

        } else {
            // Password did not match
            Ok(LoginResult {
                success: false,
                access_token: "".to_string(),
                refresh_token: "".to_string(),
            })
        }
    } else {
        // Email not even valid bro, but you ain't got to know that explicitly
        Ok(LoginResult {
            success: false,
            access_token: "".to_string(),
            refresh_token: "".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_auth_test() {
        assert!(
            !authenticate_account("Account_password".to_string(), "password_hash".to_string())
                .is_ok()
        );
    }

    #[test]
    fn email_validity_check() {
        let email = "emma".to_string();
        assert_ne!(true, is_valid_email(&email));
    }

    #[sqlx::test]
    async fn email_existence_check() {
        let pool = crate::server::db::init().await.unwrap();
        let email = String::from("hello@gmail.com");
        let result = email_exists(&email, &pool).await;
        assert!(result.is_ok());

        println!("{:?}", result);
    }
}
