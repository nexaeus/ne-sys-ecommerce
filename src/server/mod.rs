pub mod db;
pub mod error;

use crate::handlers::{auth, fallback_handler, health, not_implemented, product};
use axum::{Router, routing};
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

pub fn init(pool: PgPool) -> Router<()> {
    // Auth
    let auth = Router::new()
        .route("/login", routing::post(auth::login))
        .route("/register", routing::post(auth::register));
    // System Health Check
    let health = Router::new()
        .route("/live" /* Liveness */, routing::get(health::liveness))
        .route(
            "/ready", /* Readiness */
            routing::get(health::readiness),
        );
    // Products
    let products = Router::new()
        .route(
            "/",
            routing::get(product::list_products).post(product::create_product),
        )
        .route("/{slug}", routing::get(product::get_product_by_slug))
        .route(
            "/{slug}/variants",
            routing::get(not_implemented).post(not_implemented),
        );
    // Product Categories
    let categories = Router::new().route("/", routing::get(not_implemented).post(not_implemented));
    // All Api routes
    let api = Router::new()
        .route("/", routing::get(|| async { "Hello, Api!!!" }))
        .nest("/auth", auth)
        .nest("/products", products)
        .nest("/categories", categories);
    // All application routes
    Router::new()
        .nest("/health", health)
        .nest("/api", api)
        .with_state(AppState { db: pool })
        .fallback(fallback_handler)
}
