use crate::error::StartupError;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::env;

pub async fn init() -> Result<PgPool, StartupError> {
    let database_url = env::var("DATABASE_URL")?; // Postgres://[user]:[password]@localhost/[db].

    let pool: PgPool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?; // Make schema migrations.

    Ok(pool)
}
