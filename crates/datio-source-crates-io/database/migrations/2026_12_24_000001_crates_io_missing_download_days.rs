use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE TABLE crates_io.missing_download_days (date date PRIMARY KEY)")
        .unprepared()
        .await?;
    Ok(())
}
