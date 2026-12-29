use laravel::db::seeder;

// use crate::models::Tenant;

#[seeder]
pub async fn tenants() -> laravel::Result<()> {
    // Tenant::factory().count(5).create().await?;

    Ok(())
}
