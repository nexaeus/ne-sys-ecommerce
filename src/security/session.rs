use crate::{
    models::session::{Session, NewSession},
    server::error::AppError,
};
use uuid::Uuid;
use sqlx::PgPool;
use time::OffsetDateTime;

/// Create a new session
pub async fn create_session(
    data: NewSession,
    family_id: Option<&Uuid>,
    conn: &PgPool
) -> Result<Uuid, AppError> {
    let result: Uuid = if let Some(val) = family_id {
        sqlx::query_scalar("INSERT INTO sessions (
            account_id,
            family_id,
            token_hash,
            lasts_until
        ) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(&data.account_id)
        .bind(val)
        .bind(&data.token_hash)
        .bind(&data.lasts_until)
        .fetch_one(conn)
        .await?
    } else {
        sqlx::query_scalar("INSERT INTO sessions (
            account_id,
            token_hash,
            lasts_until
        ) VALUES ($1, $2, $3) RETURNING id")
        .bind(&data.account_id)
        .bind(&data.token_hash)
        .bind(&data.lasts_until)
        .fetch_one(conn)
        .await?
    };

    Ok(result)
}

/// Handle session data recovery
pub async fn get_session(session_id: &Uuid, conn: &PgPool) -> Result<Session, AppError> {
    let result: Session = sqlx::query_as("SELECT * FROM sessions WHERE id=$1")
        .bind(session_id)
        .fetch_one(conn)
        .await?;

    Ok(result)
}

/// Check if session is active or has been terminated
pub async fn check_session_validity(session_id: &Uuid, conn: &PgPool) -> Result<bool, AppError> {
    let result: bool = sqlx::query_scalar("SELECT is_terminated FROM sessions WHERE id=$1")
        .bind(session_id)
        .fetch_one(conn)
        .await?;

    Ok(result)
}

/// Handle session refresh and rollover
pub struct RolloverParams {
    pub token_hash: String,
    pub lasts_until: OffsetDateTime,
}

pub async fn rollover_session(
    current_session_id: &Uuid,
    params: RolloverParams,
    conn: &PgPool
) -> Result<Option<Uuid>, AppError> {
    let session_is_valid = check_session_validity(current_session_id,conn).await?;
    let Session {account_id, family_id, ..} = get_session(current_session_id, conn).await?;
    let RolloverParams {token_hash, lasts_until} = params;

    if session_is_valid {
        let new_session_id = create_session(
            NewSession {
                account_id,
                token_hash,
                lasts_until,
            },
            Some(&family_id),
            conn
        ).await?;
        // Kill old session
        let _ = terminate_session_by_id(current_session_id, conn).await;

        Ok(Some(new_session_id))
    } else {
        Ok(None)
    }
}

/// Handle session termination based on session id
pub async fn terminate_session_by_id(session_id: &Uuid, conn: &PgPool) -> Result<(u64), AppError> {
    let result = sqlx::query("UPDATE sessions SET is_terminated=TRUE WHERE id=$1")
        .bind(session_id)
        .execute(conn)
        .await?.rows_affected();

    // Create Log

    Ok(result)
}

/// Handle session termination based on account id i.e during a logout
pub async fn terminate_session_by_account_id(account_id: &Uuid, conn: &PgPool) -> Result<(u64), AppError> {
    let result = sqlx::query("UPDATE sessions SET is_terminated=TRUE WHERE account_id=$1")
    .bind(account_id)
    .execute(conn)
    .await?.rows_affected();

    // Create Log

    Ok(result)
}

/// Handle session termination based on family id i.e during a refresh failure
pub async fn terminate_session_by_family_id(family_id: &Uuid, conn: &PgPool) -> Result<(u64), AppError> {
    let result = sqlx::query("UPDATE sessions SET is_terminated=TRUE WHERE family_id=$1")
    .bind(family_id)
    .execute(conn)
    .await?.rows_affected();

    // Create Log

    Ok(result)
}
