use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("marketplace_fee_presets", |table| {
            table.id();
            table
                .foreign_id("tenant_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
            table.string("marketplace");
            table.decimal("commission_pct", 5, 2).default(0);
            table.decimal("service_fee_pct", 5, 2).default(0);
            table.decimal("tax_pct", 5, 2).default(0);
            table.decimal("fixed_fee", 12, 2).default(0);
            table.timestamps();
            table.index(["tenant_id", "marketplace"]);
        })
        .await
}
