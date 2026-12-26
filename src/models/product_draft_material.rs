use laravel::time::Timestamp;

#[derive(Debug, Clone)]
pub struct ProductDraftMaterial {
    pub id: u64,
    pub tenant_id: u64,
    pub product_id: u64,
    pub material_name: String,
    pub qty: f32,
    pub unit: String,
    pub unit_cost: f32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
