use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE go_registry.versions ADD COLUMN info jsonb, ADD COLUMN info_checked_at timestamptz;
         CREATE INDEX versions_info_pending ON go_registry.versions (id) WHERE info_checked_at IS NULL;",
    )
    .unprepared()
    .await?;
    Ok(())
}
