use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name");
            table.string("slug");
            table.string("tenant_id").nullable();
            table.timestamps();
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX tags_slug_unique ON tags (slug) WHERE tenant_id IS NULL")
        .statement()
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX tags_tenant_id_slug_unique ON tags (tenant_id, slug) WHERE tenant_id IS NOT NULL",
    )
    .statement()
    .await?;
    Ok(())
}
