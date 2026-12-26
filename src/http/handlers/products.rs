use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::Value;

use crate::models::Product;

#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct NewProduct {
    #[validate(required)]
    pub tenant_id: u64,
    #[validate(required)]
    pub status: String,
    #[validate(required)]
    pub origin: String,
    pub marketplace: Option<String>,
    pub source_url: Option<String>,
    pub external_id: Option<String>,
    pub ingest_batch_id: Option<String>,
    pub ingest_status: Option<String>,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub price: f32,
    pub rating: Option<f32>,
    #[validate(required)]
    pub sales_count: u64,
    pub specs_json: Option<Value>,
    pub variants_json: Option<Value>,
}

#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct EditProduct {
    pub status: Sometimes<String>,
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    pub price: Sometimes<f32>,
    pub rating: Sometimes<Option<f32>>,
    pub sales_count: Sometimes<u64>,
    pub specs_json: Sometimes<Option<Value>>,
    pub variants_json: Sometimes<Option<Value>>,
}

pub async fn index() -> laravel::Result<Json<Vec<Product>>> {
    let product = Product::query()
        .latest(Product::created_at)
        .order_by(Product::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(product))
}

pub async fn show(product: Product) -> Json<Product> {
    Json(product)
}

pub async fn store(Valid(input): Valid<NewProduct>) -> laravel::Result<Created<Product>> {
    let product = create!(Product { ..input }).await?;

    Ok(Created(product))
}

pub async fn update(mut product: Product, Valid(input): Valid<EditProduct>) -> laravel::Result<Json<Product>> {
    update!(product { ..input }).await?;

    Ok(Json(product))
}

pub async fn destroy(product: Product) -> laravel::Result<NoContent> {
    product.delete().await?;

    Ok(NoContent)
}
