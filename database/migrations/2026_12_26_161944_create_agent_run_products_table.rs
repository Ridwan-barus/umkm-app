use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("agent_run_products", |table| {
            table.id();
            table.foreign_id("tenant_id").constrained().cascade_on_delete();
            table.foreign_id("agent_run_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();

            table.unique(["agent_run_id", "product_id"]);
            table.index(["tenant_id", "product_id"]);
        })
        .await
}
