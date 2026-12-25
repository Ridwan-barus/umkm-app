use laravel::db::seeder;
use laravel::model::create;

mod tenants;

pub use tenants::tenants;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    tenants().await?;

    Ok(())
}
