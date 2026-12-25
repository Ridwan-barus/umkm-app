use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_draft_materials", |table| {
            table.id();
            table.foreign_id("tenant_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();

            table.string("material_name");
            table.decimal("qty", 12, 3);
            table.string("unit");
            table.decimal("unit_cost", 14, 2);
            table.timestamps();

            table.index(&["tenant_id", "product_id"]);
        })
        .await
}
