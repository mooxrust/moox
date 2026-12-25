use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("moox_tenancy_provisioning").await? {
        return Ok(());
    }
    tx.schema()
        .create("moox_tenancy_provisioning", |table| {
            table.string("tenant_id").primary();
            table.string("installation_id");
        })
        .await
}
