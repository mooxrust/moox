use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("moox_jobs_profile", |table| {
            table.string("connection").primary();
            table.small_integer("verbosity");
            table.small_integer("density");
        })
        .await
}
