use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct ProductReview {
    pub id: u64,
    pub tenant_id: u64,
    pub product_id: u64,
    pub rating: i16,
    pub body: String,
    pub scraped_at: Timestamp,
}

#[factory(ProductReview)]
pub struct ProductReviewFactory;

impl ProductReviewFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductReview> {
        create!(ProductReview {
            tenant_id: fake.number(1..=1_000_000) as u64,
            product_id: fake.number(1..=1_000_000) as u64,
            rating: fake.number(1..=5) as i16,
            body: fake.sentence(),
            scraped_at: laravel::now(),
        })
    }

    pub fn build(
        tenant_id: u64,
        product_id: u64,
        rating: i16,
        body: impl Into<String>,
    ) -> impl IntoCreate<ProductReview> {
        create!(ProductReview {
            tenant_id: tenant_id,
            product_id: product_id,
            rating: rating,
            body: body.into(),
            scraped_at: laravel::now(),
        })
    }
}
