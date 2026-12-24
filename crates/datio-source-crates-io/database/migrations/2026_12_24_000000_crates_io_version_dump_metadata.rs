use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE crates_io.versions
         ADD COLUMN linecounts jsonb,
         ADD COLUMN trustpub_data jsonb",
    )
    .unprepared()
    .await?;
    Ok(())
}
