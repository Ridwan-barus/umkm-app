use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("agent_runs", |table| {
            table.id();
            table.foreign_id("tenant_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").nullable().constrained().null_on_delete();

            table.string("request_id");
            table.string("run_type"); // draft_generation / prodict_analysis
            table.string("model");
            table.string("prompt_version");
            table.string("status");
            table.integer("token_used").default(0);
            table.string("error_code").nullable();
            table.timestamps();

            table.index(["tenant_id", "run_type"]);
        })
        .await
}
