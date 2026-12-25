use laravel::time::Timestamp;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    Published,
    Draft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductOrigin {
    Scraped,
    AiAgent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: u64,
    pub tenant_id: u64,
    pub status: ProductStatus,
    pub origin: ProductOrigin,
    pub marketplace: Option<String>,
    pub source_url: Option<String>,
    pub external_id: Option<String>,
    pub ingest_batch_id: Option<String>,
    pub ingest_status: Option<String>,
    pub title: String,
    pub price: Decimal,
    pub rating: Option<Decimal>,
    pub sales_count: i64,
    pub specs_json: Option<Value>,
    pub variants_json: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
