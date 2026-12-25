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

            table.string("marketplace").nullable();
            table.text("source_url").nullable();
            table.string("external_id").nullable();
            table.string("ingest_batch_id").nullable();
            // queued / parsed / partial / failed
            table.string("ingest_status").nullable();

            table.string("title");
            table.decimal("price", 14, 2).default(0);
            table.decimal("rating", 3, 2).nullable();
            table.big_integer("sales_count").default(0);

            table.jsonb("specs_json").nullable();
            table.jsonb("variants_json").nullable();

            table.timestamps();

            table.index(&["tenant_id", "status"]);
            table.index(&["tenant_id", "marketplace", "status"]);
            table.unique(&[
                "tenant_id",
                "marketplace",
                "source_url",
                "external_id",
                "ingest_batch_id",
            ]);
        })
        .await
}
