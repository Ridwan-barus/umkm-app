use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{MarketplaceFeePreset, Product};

#[model]
pub struct Tenant {
    pub id: u64,
    pub name: String,
    #[default]
    pub plan: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub products: HasMany<Product>,
    #[has_many]
    pub fee_presets: HasMany<MarketplaceFeePreset>,
}

#[factory(Tenant)]
pub struct TenantFactory;

impl TenantFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tenant> {
        create!(Tenant {
            name: fake.name(),
            plan: "free",
        })
    }
}
