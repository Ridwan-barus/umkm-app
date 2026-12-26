use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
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

#[factory(ProductDraftMaterial)]
pub struct ProductDraftMaterialFactory;

impl ProductDraftMaterialFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductDraftMaterial> {
        create!(ProductDraftMaterial {
            tenant_id: fake.number(1..=1_000_000) as u64,
            product_id: fake.number(1..=1_000_000) as u64,
            material_name: fake.name(),
            qty: fake.number(1..=10) as f32,
            unit: "k",
            unit_cost: fake.number(1..=1_000) as f32,
        })
    }
}
