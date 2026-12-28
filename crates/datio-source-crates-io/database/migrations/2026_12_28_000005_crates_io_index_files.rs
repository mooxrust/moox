use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE crates_io.index_files (
             path text PRIMARY KEY,
             lines jsonb NOT NULL,
             fetched_at timestamptz NOT NULL DEFAULT now()
         );",
    )
    .unprepared()
    .await?;
    Ok(())
}
