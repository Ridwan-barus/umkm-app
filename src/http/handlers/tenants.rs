use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::Tenant;

#[laravel::input(fills = Tenant)]
#[validate(anyone)]
pub struct NewTenant {
    #[validate(required, max_length(160))]
    pub name: String,
    #[validate(required, max_length(32))]
    pub plan: String,
}

#[laravel::input(fills = Tenant)]
#[validate(anyone)]
pub struct EditTenant {
    #[validate(required, max_length(160))]
    pub name: Sometimes<String>,
    #[validate(required, max_length(32))]
    pub plan: Sometimes<String>,
}

pub async fn index() -> laravel::Result<Json<Vec<Tenant>>> {
    let tenant = Tenant::query()
        .latest(Tenant::created_at)
        .order_by(Tenant::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(tenant))
}

pub async fn show(tenant: Tenant) -> Json<Tenant> {
    Json(tenant)
}

pub async fn store(Valid(input): Valid<NewTenant>) -> laravel::Result<Created<Tenant>> {
    let tenant = create!(Tenant { ..input }).await?;

    Ok(Created(tenant))
}

pub async fn update(mut tenant: Tenant, Valid(input): Valid<EditTenant>) -> laravel::Result<Json<Tenant>> {
    update!(tenant { ..input }).await?;

    Ok(Json(tenant))
}

pub async fn destroy(tenant: Tenant) -> laravel::Result<NoContent> {
    tenant.delete().await?;

    Ok(NoContent)
}
