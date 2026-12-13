use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Product Model
#[derive(Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: Uuid,
    pub category_id: Uuid,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub base_price: i64,
    pub images: Vec<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// New Product Creation Model
#[derive(Deserialize)]
pub struct CreateProduct {
    pub category_id: Uuid,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub base_price: i64,
    pub images: Vec<String>,
}
