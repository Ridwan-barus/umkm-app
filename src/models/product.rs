use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

// #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
// #[serde(rename_all = "snake_case")]
// pub enum ProductStatus {
//     Published,
//     Draft,
// }
//
// #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
// #[serde(rename_all = "snake_case")]
// pub enum ProductOrigin {
//     Scraped,
//     AiAgent,
// }

#[model]
pub struct Product {
    pub id: u64,
    pub tenant_id: u64,
    pub status: String,
    pub origin: String,
    pub marketplace: Option<String>,
    pub source_url: Option<String>,
    pub external_id: Option<String>,
    pub ingest_batch_id: Option<String>,
    pub ingest_status: Option<String>,
    pub title: String,
    pub price: f32,
    pub rating: Option<f32>,
    pub sales_count: u64,
    pub specs_json: Option<Value>,
    pub variants_json: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            tenant_id: fake.number(1..=1_000_000) as u64,
            status: "draft",
            origin: "scraped",
            marketplace: None,
            source_url: None,
            external_id: None,
            ingest_batch_id: None,
            ingest_status: None,
            title: fake.sentence(),
            price: 0.0,
            rating: None,
            sales_count: 0,
            specs_json: None,
            variants_json: None,
        })
    }
}
