use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE packagist.packages ADD COLUMN details_fetched_at timestamptz;
         UPDATE packagist.packages SET details_fetched_at = fetched_at
             WHERE id IN (SELECT DISTINCT package_id FROM packagist.versions);",
    )
    .unprepared()
    .await?;
    Ok(())
}
