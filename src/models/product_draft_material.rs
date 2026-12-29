use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Product, Tenant};

#[model]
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

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

// #[factory(ProductDraftMaterial)]
// pub struct ProductDraftMaterialFactory;
//
// impl ProductDraftMaterialFactory {
//     fn definition(fake: &mut Faker) -> impl IntoCreate<ProductDraftMaterial> {
//         create!(ProductDraftMaterial {
//             tenant_id: fake.number(1..=1_000_000) as u64,
//             product_id: fake.number(1..=1_000_000) as u64,
//             material_name: fake.name(),
//             qty: fake.number(1..=10) as f32,
//             unit: "k",
//             unit_cost: fake.number(1..=1_000) as f32,
//         })
//     }
// }
