use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("post_tag", |table| {
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.string("tenant_id").nullable();
            table.unique(["post_id", "tag_id"]);
        })
        .await?;
    tx.query(
        "ALTER TABLE post_tag ALTER COLUMN tenant_id SET DEFAULT nullif(current_setting('app.current_tenant', true), '')",
    )
    .statement()
    .await?;
    Ok(())
}
