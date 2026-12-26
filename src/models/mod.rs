mod agent_run;
mod product;
mod product_draft_material;
mod product_review;
mod tenant;
mod user;

pub use agent_run::{AgentRun, AgentRunProduct};
pub use product::{Product, ProductFactory};
pub use product_draft_material::ProductDraftMaterial;
pub use product_review::ProductReview;
pub use tenant::{Tenant, TenantFactory};
pub use user::{User, UserFactory};

#[derive(Debug, Clone, Copy)]
pub struct TenantScope {
    pub tenant_id: u64,
}
