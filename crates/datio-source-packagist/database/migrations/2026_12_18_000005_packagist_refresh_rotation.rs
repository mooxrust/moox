use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE packagist.packages
             ADD COLUMN details_queued_at timestamptz,
             ADD COLUMN statistics_checked_at timestamptz,
             ADD COLUMN statistics_queued_at timestamptz,
             ADD COLUMN dependents_checked_at timestamptz,
             ADD COLUMN dependents_queued_at timestamptz;
         CREATE INDEX packages_details_rotation ON packagist.packages (details_fetched_at NULLS FIRST, id)
             WHERE deleted_at IS NULL;
         CREATE INDEX packages_statistics_rotation
             ON packagist.packages (statistics_checked_at NULLS FIRST, downloads_total DESC NULLS LAST)
             WHERE deleted_at IS NULL;",
    )
    .unprepared()
    .await?;
    Ok(())
}
