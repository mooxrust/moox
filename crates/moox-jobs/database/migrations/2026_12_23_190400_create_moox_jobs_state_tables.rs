use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("moox_jobs_counters", |table| {
            table.string("connection");
            table.string("queue");
            table.big_integer("total");
            table.primary(["connection", "queue"]);
        })
        .await?;
    tx.schema()
        .create("moox_jobs_health", |table| {
            table.string("connection").primary();
            table.text("payload");
        })
        .await?;
    Ok(())
}
