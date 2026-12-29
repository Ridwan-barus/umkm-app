use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("tenant_id").constrained().cascade_on_delete();

            // published / draft
            table.string("status").default("draft");
            // scraped / ai agent
            table.string("origin");
            table.string("import_batch_id").nullable();
            table.string("marketplace");
            table.string("title");
            table.decimal("price", 14, 2).default(0);
            table.decimal("estimated_hpp", 14, 2).nullable();
            table.decimal("estimated_fee_tax", 14, 2).nullable();
            table.decimal("estimated_margin_pct", 6, 2).nullable();
            table.decimal("rating", 3, 2).nullable();
            table.integer("sales_count").default(0);
            table.jsonb("specs_json").nullable();
            table.jsonb("variants_json").nullable();

            table.timestamps();

            table.index(["tenant_id", "status", "marketplace"]);
            table.index(["tenant_id", "import_batch_id"]);
        })
        .await
}
