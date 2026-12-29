use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE datio.source_statistics (
             source_status_id bigint NOT NULL REFERENCES datio.source_statuses(id) ON DELETE CASCADE,
             key text NOT NULL,
             label text NOT NULL,
             value bigint CHECK (value >= 0),
             unit text NOT NULL CHECK (unit IN ('records','bytes')),
             accuracy text NOT NULL CHECK (accuracy IN ('exact','estimated')),
             observed_at timestamptz NOT NULL,
             PRIMARY KEY (source_status_id, key)
         );
         ALTER TABLE datio.source_statuses
             ADD COLUMN statistics_error_at timestamptz,
             ADD COLUMN statistics_error_message text;",
    )
    .unprepared()
    .await?;
    Ok(())
}
