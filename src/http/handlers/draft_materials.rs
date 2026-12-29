// use laravel::http::{Created, NoContent};
// use laravel::model::{create, update};
// use laravel::prelude::*;
// use laravel::validation::Sometimes;
//
// use crate::models::ProductDraftMaterial;
//
// #[laravel::input(fills = ProductDraftMaterial)]
// #[validate(anyone)]
// pub struct NewDraftMaterial {
//     #[validate(required)]
//     pub tenant_id: u64,
//     #[validate(required)]
//     pub product_id: u64,
//     #[validate(required, max_length(180))]
//     pub material_name: String,
//     #[validate(required)]
//     pub qty: f32,
//     #[validate(required, max_length(32))]
//     pub unit: String,
//     #[validate(required)]
//     pub unit_cost: f32,
// }
//
// #[laravel::input(fills = ProductDraftMaterial)]
// #[validate(anyone)]
// pub struct EditDraftMaterial {
//     #[validate(required, max_length(180))]
//     pub material_name: Sometimes<String>,
//     pub qty: Sometimes<f32>,
//     #[validate(required, max_length(32))]
//     pub unit: Sometimes<String>,
//     pub unit_cost: Sometimes<f32>,
// }
//
// pub async fn index() -> laravel::Result<Json<Vec<ProductDraftMaterial>>> {
//     let material = ProductDraftMaterial::query()
//         .latest(ProductDraftMaterial::created_at)
//         .order_by(ProductDraftMaterial::id.desc())
//         .limit(100)
//         .get()
//         .await?;
//
//     Ok(Json(material))
// }
//
// pub async fn show(material: ProductDraftMaterial) -> Json<ProductDraftMaterial> {
//     Json(material)
// }
//
// pub async fn store(Valid(input): Valid<NewDraftMaterial>) -> laravel::Result<Created<ProductDraftMaterial>> {
//     let material = create!(ProductDraftMaterial { ..input }).await?;
//
//     Ok(Created(material))
// }
//
// pub async fn update(
//     mut material: ProductDraftMaterial,
//     Valid(input): Valid<EditDraftMaterial>,
// ) -> laravel::Result<Json<ProductDraftMaterial>> {
//     update!(material { ..input }).await?;
//
//     Ok(Json(material))
// }
//
// pub async fn destroy(material: ProductDraftMaterial) -> laravel::Result<NoContent> {
//     material.delete().await?;
//
//     Ok(NoContent)
// }
