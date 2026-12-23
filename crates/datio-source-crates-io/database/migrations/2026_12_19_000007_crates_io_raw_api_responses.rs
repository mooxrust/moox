use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE crates_io.api_responses (
             path text PRIMARY KEY,
             response jsonb NOT NULL,
             fetched_at timestamptz NOT NULL DEFAULT now()
         );",
    )
    .unprepared()
    .await?;
    Ok(())
}
