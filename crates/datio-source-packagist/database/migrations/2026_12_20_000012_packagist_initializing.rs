use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE packagist.packages ADD COLUMN metadata_queued_at timestamptz;
         CREATE INDEX packages_metadata_pending ON packagist.packages (id)
             WHERE deleted_at IS NULL AND stable_modified IS NULL AND metadata_queued_at IS NULL;",
    )
    .unprepared()
    .await?;
    Ok(())
}
