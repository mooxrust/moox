use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("moox_jobs_runs", |table| {
            table.id();
            table.string("job_id");
            table.string("name");
            table.string("connection");
            table.string("queue");
            table.integer("attempt");
            table.string("outcome");
            table.big_integer("duration_ms");
            table.timestamp("finished_at");

            table.index(["finished_at"]);
            table.index(["name"]);
        })
        .await
}
