use crate::{app::AppState, error::AppError};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, sqlx::FromRow)]
struct Product {
    id: String,
    category_id: String,
    slug: String,
    title: String,
    description: String,
    base_price: i64,
    images: Vec<String>,
    is_active: bool,
    created_at: String,
}

#[axum_macros::debug_handler]
/// View all products.
pub async fn list_products(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let all_products: Vec<Product> = sqlx::query_as("SELECT * FROM products")
        .fetch_all(state.db())
        .await?;

    Ok((StatusCode::OK, Json(all_products)))
}

#[axum_macros::debug_handler]
/// View a single specified product.
pub async fn get_product_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let product: Product = sqlx::query_as("SELECT * FROM products WHERE slug=$1")
        .bind(slug)
        .fetch_one(state.db())
        .await?;

    Ok((StatusCode::OK, Json(product)))
}

#[derive(Deserialize)]
pub struct CreateProduct {
    category_id: String,
    slug: String,
    title: String,
    description: String,
    base_price: i64,
    images: Vec<String>,
}

#[axum_macros::debug_handler]
/// Create a new product listing.
pub async fn create_product(
    State(state): State<AppState>,
    data: Json<CreateProduct>,
) -> Result<impl IntoResponse, AppError> {
    let query_text = "INSERT INTO products (
        category_id,
        slug,
        title,
        description,
        base_price,
        images
    )
    VALUES ($1, $2, $3, $4, $5, $6)
    RETURNING *";

    let product: Product = sqlx::query_as(query_text)
        .bind(&data.category_id)
        .bind(&data.slug)
        .bind(&data.title)
        .bind(&data.description)
        .bind(&data.base_price)
        .bind(&data.images)
        .fetch_one(state.db())
        .await?;

    Ok((StatusCode::CREATED, Json(product)))
}
