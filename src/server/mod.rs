pub mod db;
pub mod error;

use crate::{
    handlers::{
        account::register_account,
        auth::login,
        fallback_handler,
        health::{liveness, readiness},
        not_implemented,
    },
};
use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    db: PgPool,
}

impl AppState {
    pub fn db(&self) -> &PgPool {
        &self.db
    }
}

const SUB: &'static str = "Authorization Token";

pub fn init(pool: PgPool) -> Router<()> {
    // Auth
    let auth = Router::new()
        .route("/refresh", post(not_implemented))
        .route("/login", post(login))
        .route("/logout", post(not_implemented));

    // Accounts
    let account = Router::new().route("/register", post(register_account));

    // System Health Check
    let health = Router::new()
        .route("/live" /* Liveness */, get(liveness))
        .route("/ready" /* Readiness */, get(readiness));

    // All Api routes
    let api = Router::new()
        .nest("/auth", auth)
        .nest("/account", account);

    // All application routes
    Router::new()
        .nest("/health", health)
        .nest("/api", api)
        .with_state(AppState {
            db: pool,
        })
        .fallback(fallback_handler)
}
