use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE go_registry.versions ADD COLUMN index_extra jsonb;
         CREATE TABLE go_registry.vulnerabilities (
             path text PRIMARY KEY,
             data jsonb NOT NULL,
             fetched_at timestamptz NOT NULL DEFAULT now(),
             removed_at timestamptz
         );",
    )
    .unprepared()
    .await?;
    Ok(())
}
