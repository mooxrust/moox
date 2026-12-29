use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // IF NOT EXISTS lets a live installation build the index beforehand with
    // CREATE INDEX CONCURRENTLY, so this migration does not block writes.
    tx.query(
        "CREATE INDEX IF NOT EXISTS versions_queue ON go_registry.versions
             ((version ~ '[-.][0-9]{14}-[0-9a-f]{12}'), indexed_at DESC, id DESC)
             WHERE manifest_status = 'pending' OR info_checked_at IS NULL;
         DROP INDEX go_registry.versions_pending;
         DROP INDEX go_registry.versions_info_pending;",
    )
    .unprepared()
    .await?;
    Ok(())
}
