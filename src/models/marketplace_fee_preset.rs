// src/models/marketplace_fee_preset.rs
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Tenant;

#[model]
pub struct MarketplaceFeePreset {
    pub id: u64,
    pub tenant_id: Option<u64>,
    pub marketplace: String,
    #[default]
    pub commission_pct: Decimal,
    #[default]
    pub service_fee_pct: Decimal,
    #[default]
    pub tax_pct: Decimal,
    #[default]
    pub fixed_fee: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Option<Tenant>>,
}
