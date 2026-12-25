use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_reviews", |table| {
            table.id();
            table.foreign_id("tenant_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();

            table.small_integer("rating");
            table.text("body");
            table.timestamp("scraped_at").use_current();

            table.index(&["tenant_id", "product_id", "scraped_at"]);
        })
        .await
}
