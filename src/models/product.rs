use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{ProductDraftMaterial, Tenant, User};

#[model]
pub struct Product {
    pub id: u64,
    pub tenant_id: u64,
    #[default]
    pub status: String,
    pub origin: String,
    pub import_batch_id: Option<String>,
    pub marketplace: String,
    pub title: String,
    #[default]
    pub price: Decimal,
    pub estimated_hpp: Option<Decimal>,
    pub estimated_fee_tax: Option<Decimal>,
    pub estimated_margin_pct: Option<Decimal>,
    pub rating: Option<Decimal>,
    #[default]
    pub sales_count: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
    #[has_many]
    pub materials: HasMany<ProductDraftMaterial>,
}

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view(user: &User, product: &Product) -> bool {
        user.id == product.tenant_id
    }

    pub fn update(user: &User, product: &Product) -> bool {
        user.id == product.tenant_id
    }

    pub fn delete(user: &User, product: &Product) -> bool {
        user.id == product.tenant_id
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            tenant_id: 1_u64,
            status: "draft".to_string(),
            origin: "csv_import".to_string(),
            import_batch_id: None::<String>,
            marketplace: "shopee".to_string(),
            title: fake.sentence(),
            price: Decimal::from(50_000),
            estimated_hpp: None::<Decimal>,
            estimated_fee_tax: None::<Decimal>,
            estimated_margin_pct: None::<Decimal>,
            rating: None::<Decimal>,
            sales_count: 0_i32,
        })
    }
}
