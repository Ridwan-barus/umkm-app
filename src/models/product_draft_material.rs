use laravel::time::Timestamp;
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct ProductDraftMaterial {
    pub id: u64,
    pub tenant_id: u64,
    pub product_id: u64,
    pub material_name: String,
    pub qty: Decimal,
    pub unit: String,
    pub unit_cost: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
