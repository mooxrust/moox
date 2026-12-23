use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE npm_registry.sync_state ADD COLUMN finalized_at timestamptz;
         CREATE INDEX npm_unchecked_downloads ON npm_registry.packages (id)
             WHERE NOT deleted AND refreshed_at IS NOT NULL AND downloads_checked_at IS NULL;",
    )
    .unprepared()
    .await?;
    Ok(())
}
