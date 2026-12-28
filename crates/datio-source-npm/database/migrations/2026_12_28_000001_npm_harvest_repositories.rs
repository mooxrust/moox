use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE npm_registry.sync_state
         ADD COLUMN harvest_repositories bigint NOT NULL DEFAULT 0;",
    )
    .unprepared()
    .await?;
    Ok(())
}
