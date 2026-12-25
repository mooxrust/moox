use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("title");
            table.string("slug");
            table.string("tenant_id").nullable();
            table.text("body");
            table.timestamp("published_at").nullable();
            table.timestamps();
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX posts_slug_unique ON posts (slug) WHERE tenant_id IS NULL")
        .statement()
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX posts_tenant_id_slug_unique ON posts (tenant_id, slug) WHERE tenant_id IS NOT NULL",
    )
    .statement()
    .await?;
    Ok(())
}
