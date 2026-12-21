use models::session::{Session, CreateSession};
use server::error::AppError;
use uuid::Uuid;
use sqlx::PgPool;

/// Create a new session
pub async fn create_session(
    data: CreateSession,
    conn: &PgPool
) -> Result<Uuid, AppError> {
    let result: Uuid = sqlx::query_as("INSERT INTO TABLE sessions (
            account_id,
            family_id,
            token_hash,
            lasts_until
    ) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(&data.account_id)
        .bind(&data.family_id)
        .bind(&data.token_hash)
        .bind(&data.lasts_until)
        .fetch_one(conn)
        .await?

    Ok(result)
}

/// Handle session data recovery
pub async fn get_session(session_id: String, conn: &PgPool) -> Result<Session, AppError> {
    let result: Session = sqlx::query_as("SELECT * FROM sessions WHERE id=$1")
        .bind(&session_id)
        .fetch_one(conn)
        .await?

    Ok(result)
}

/// Check if session is active or has been terminated
pub async fn check_session_validity(session_id: Uuid, conn: &PgPool) -> Result<bool, AppError> {
    let result: bool = sqlx::query_as("SELECT is_terminated FROM sessions WHERE id=$1")
        .bind(&session_id)
        .fetch_one(conn)
        .await?

    Ok(result)
}

/// Handle session refresh and rollover
pub async fn rollover_session(
    current_session_id: Uuid, 
    conn: &PgPool
) -> Result<Option<Uuid>, AppError> {
    let session_is_valid = check_session_validity(current_session_id,conn).await?;
    let Session {account_id, family_id, ...} = get_session().await?;

    if session_is_valid {
        let new_session_id = create_session(
            CreateSession {
                account_id,
                family_id,
                token_hash: "",
                lasts_until: "",
            },
            conn
        ).await?;
        // Kill old session
        let _ = terminate_session(current_session_id, conn).await;

        Ok(Some(new_session_id))
    } else {
        Ok(None)
    }
}

/// Handle session termination including all ancestor sessions
pub fn terminate_session(session_id: Uuid, conn: &PgPool) -> Result<(), AppError> {
    let _ = sqlx::query("ALTER TABLE sessions SET is_terminated=TRUE WHERE id=$1")
        .bind(session_id)
        .execute(conn)
        .await?;

    Ok(())
}
