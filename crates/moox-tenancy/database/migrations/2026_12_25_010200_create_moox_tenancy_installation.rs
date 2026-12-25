use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("moox_tenancy_installation").await? {
        return Ok(());
    }
    tx.schema()
        .create("moox_tenancy_installation", |table| {
            table.string("id").primary();
        })
        .await
}
