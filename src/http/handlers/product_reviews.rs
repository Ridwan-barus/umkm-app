// use laravel::http::{Created, NoContent};
// use laravel::model::{create, update};
// use laravel::prelude::*;
// use laravel::validation::Sometimes;
//
// use crate::models::ProductReview;
//
// #[laravel::input(fills = ProductReview)]
// #[validate(anyone)]
// pub struct NewProductReview {
//     #[validate(required)]
//     pub tenant_id: u64,
//     #[validate(required)]
//     pub product_id: u64,
//     #[validate(required)]
//     pub rating: i16,
//     #[validate(required)]
//     pub body: String,
// }
//
// #[laravel::input(fills = ProductReview)]
// #[validate(anyone)]
// pub struct EditProductReview {
//     pub rating: Sometimes<i16>,
//     pub body: Sometimes<String>,
// }
//
// pub async fn index() -> laravel::Result<Json<Vec<ProductReview>>> {
//     let review = ProductReview::query()
//         .latest(ProductReview::scraped_at)
//         .order_by(ProductReview::id.desc())
//         .limit(100)
//         .get()
//         .await?;
//
//     Ok(Json(review))
// }
//
// pub async fn show(review: ProductReview) -> Json<ProductReview> {
//     Json(review)
// }
//
// pub async fn store(Valid(input): Valid<NewProductReview>) -> laravel::Result<Created<ProductReview>> {
//     let review = create!(ProductReview { ..input }).await?;
//
//     Ok(Created(review))
// }
//
// pub async fn update(
//     mut review: ProductReview,
//     Valid(input): Valid<EditProductReview>,
// ) -> laravel::Result<Json<ProductReview>> {
//     update!(review { ..input }).await?;
//
//     Ok(Json(review))
// }
//
// pub async fn destroy(review: ProductReview) -> laravel::Result<NoContent> {
//     review.delete().await?;
//
//     Ok(NoContent)
// }
