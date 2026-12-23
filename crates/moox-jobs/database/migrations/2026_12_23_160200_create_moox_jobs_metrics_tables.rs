use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("moox_jobs_snapshots", |table| {
            table.string("connection").primary();
            table.text("payload");
        })
        .await?;
    tx.schema()
        .create("moox_jobs_minutes", |table| {
            table.big_integer("at");
            table.string("connection");
            table.string("queue");
            table.text("payload");
            table.primary(["at", "connection", "queue"]);
        })
        .await?;
    tx.schema()
        .alter("moox_jobs_workers", |table| {
            table.index(["last_seen_at"]);
        })
        .await?;
    tx.schema()
        .alter("moox_jobs_runs", |table| {
            table.index(["connection", "queue", "finished_at", "id"]);
            table.index(["job_id"]);
        })
        .await?;
    tx.query(
        "DELETE FROM moox_jobs_runs WHERE id IN (
            SELECT id FROM (
                SELECT id, ROW_NUMBER() OVER (
                    PARTITION BY connection, queue ORDER BY finished_at DESC, id DESC
                ) AS position FROM moox_jobs_runs
            ) AS ranked WHERE position > 1000
        )",
    )
    .delete()
    .await?;
    Ok(())
}
