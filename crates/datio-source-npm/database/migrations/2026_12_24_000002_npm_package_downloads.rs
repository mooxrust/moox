use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE npm_registry.package_downloads (
             package_id bigint NOT NULL REFERENCES npm_registry.packages (id),
             date date NOT NULL,
             downloads bigint NOT NULL,
             PRIMARY KEY (package_id, date)
         );
         CREATE INDEX npm_package_downloads_by_date ON npm_registry.package_downloads (date);
         CREATE INDEX npm_daily_downloads ON npm_registry.packages (downloads_checked_at, id)
             WHERE NOT deleted AND refreshed_at IS NOT NULL AND downloads IS NOT NULL;",
    )
    .unprepared()
    .await?;
    Ok(())
}
