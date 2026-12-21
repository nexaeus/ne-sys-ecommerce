use crate::server::error::AppError;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::env;

pub async fn init() -> Result<PgPool, AppError> {
    let database_url = env::var("DATABASE_URL")?; // Postgres://[Account]:[password]@localhost/[db].

    let pool: PgPool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?; // Make schema migrations.

    Ok(pool)
}

// Unit tests for db connection.
#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test]
    async fn db_conn_test() {
        match init().await {
            Ok(_) => (),
            Err(err) => panic!("{err:?}"),
        }
    }
}
