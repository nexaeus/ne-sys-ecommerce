mod handlers;
mod middleware;
mod models;
mod security;
mod server;

#[tokio::main]
async fn main() -> Result<(), server::error::AppError> {
    let db_connection_pool = server::db::init().await?; // Database connection pool creation.
    let app = server::init(db_connection_pool.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
