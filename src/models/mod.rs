mod agent_run;
mod marketplace_fee_preset;
mod product;
mod product_draft_material;
mod tenant;
mod user;

pub use agent_run::AgentRun;
pub use marketplace_fee_preset::MarketplaceFeePreset;
pub use product::{Product, ProductPolicy};
pub use product_draft_material::ProductDraftMaterial;
pub use tenant::Tenant;
pub use user::{User, UserFactory};

#[derive(Debug, Clone, Copy)]
pub struct TenantScope {
    pub tenant_id: u64,
}
