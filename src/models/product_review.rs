use laravel::{model::model, time::Timestamp};

#[model]
pub struct ProductReview {
    pub id: u64,
    pub tenant_id: u64,
    pub product_id: u64,
    pub rating: i16,
    pub body: String,
    pub scraped_at: Timestamp,
}
