use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE go_registry.sync_state ADD COLUMN finalized_at timestamptz;
         ALTER TABLE go_registry.modules ADD COLUMN details_checked_at timestamptz;
         CREATE INDEX modules_details_pending ON go_registry.modules (id) WHERE details_checked_at IS NULL;",
    )
    .unprepared()
    .await?;
    Ok(())
}
