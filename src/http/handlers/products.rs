// use laravel::http::{Created, NoContent};
use laravel::inertia::{self, Page, props};
// use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::Sometimes;
// use serde_json::Value;

// use crate::http::handlers::products;
use crate::models::{Product, ProductPolicy, User};

#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct NewProduct {
    #[validate(required)]
    pub tenant_id: u64,
    #[validate(required)]
    pub status: String,
    #[validate(required)]
    pub origin: String,
    pub marketplace: String,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub price: Decimal,
    pub estimated_hpp: Option<Decimal>,
    pub estimated_fee_tax: Option<Decimal>,
    pub estimated_margin_pct: Option<Decimal>,
    pub rating: Option<Decimal>,
    #[validate(required)]
    pub sales_count: i32,
    // pub specs_json: Option<Value>,
    // pub variants_json: Option<Value>,
}

#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct EditProduct {
    pub status: Sometimes<String>,
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    pub price: Sometimes<Decimal>,
    pub rating: Sometimes<Option<Decimal>>,
    pub sales_count: Sometimes<i32>,
    // pub specs_json: Sometimes<Option<Value>>,
    // pub variants_json: Sometimes<Option<Value>>,
}

#[laravel::query]
pub struct ProductFilters {
    pub status: Option<String>,      // "published" | "draft"
    pub marketplace: Option<String>, // "all" | "shopee" | "tiktok" | "tokopedia"
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

pub async fn index(
    Authenticated(_user): Authenticated<User>,
    Query(filters): Query<ProductFilters>,
) -> laravel::Result<Page> {
    let status = match filters.status.as_deref() {
        Some("draft") => "draft",
        _ => "published",
    };

    let mut query = Product::query().filter(Product::status.eq(status));

    if let Some(mp) = filters.marketplace.as_deref() {
        if !mp.is_empty() && mp != "all" {
            query = query.filter(Product::marketplace.eq(mp));
        }
    }

    let products = query
        .latest(Product::created_at)
        .order_by(Product::id.desc())
        .paginate(12)
        .await?;

    let marketplace = filters.marketplace.unwrap_or_else(|| "all".to_string());
    let filter_props = serde_json::json!({
        "status": status,
        "marketplace": marketplace,
    });

    Ok(inertia::render(
        "Products/Index",
        props! {
            products,
            filters => filter_props,
        },
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::view, &product).await?;
    Ok(inertia::render("Products/Show", props! { product }))
}

// pub async fn store(Valid(input): Valid<NewProduct>) -> laravel::Result<Created<Product>> {
//     let product = create!(Product { ..input }).await?;
//
//     Ok(Created(product))
// }
//
// pub async fn update(mut product: Product, Valid(input): Valid<EditProduct>) -> laravel::Result<Json<Product>> {
//     update!(product { ..input }).await?;
//
//     Ok(Json(product))
// }
//
// pub async fn destroy(product: Product) -> laravel::Result<NoContent> {
//     product.delete().await?;
//
//     Ok(NoContent)
// }
